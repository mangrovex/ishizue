import {expect, test, type Page} from '@playwright/test';
import type {Opportunity, Role} from '../src/api';

const scope = '/api/v1/tenants/1/companies/1';
const path = scope + '/crm/opportunities';
const quotePath = scope + '/quotations/101';
const opportunity: Opportunity = {
  id: 41, title: 'Renovación sintética', customer_id: 11, product_id: 13,
  quantity: 2, unit_price_minor: 1025, revision: 0, quotation_id: null,
};

async function fixture(page: Page, role: Role) {
  const writes: unknown[] = [];
  let item: Opportunity | null = role === 'seller' ? null : opportunity;
  await page.route('**/api/v1/**', async route => {
    const request = route.request();
    const url = new URL(request.url());
    if (url.pathname === scope + '/quotations') {
      return route.fulfill({json: {items: [], next_after: null, role}});
    }
    if (url.pathname === scope + '/metadata/models') {
      return route.fulfill({json: {generation: 1, revision: 1, models: ['sales.quotation']}});
    }
    if (url.pathname === path && request.method() === 'GET') {
      return route.fulfill({json: {items: item ? [item] : [], next_after: null}});
    }
    if (url.pathname === path && request.method() === 'POST') {
      writes.push(request.postDataJSON());
      item = opportunity;
      return route.fulfill({status: 201, json: item});
    }
    if (url.pathname === path + '/41/quotation') {
      writes.push(request.postDataJSON());
      item = {...opportunity, quotation_id: 101, revision: 1};
      return route.fulfill({json: item});
    }
    if (url.pathname === quotePath) {
      return route.fulfill({json: {id: 101, total_minor: 2050, status: 'draft', revision: 0, currency: 'USD'}});
    }
    if (url.pathname.endsWith('/quotations')) return route.fulfill({status: 403, json: {}});
    return route.fulfill({status: 404, json: {}});
  });
  await page.goto('/tests/harness.html');
  await page.getByRole('button', {name: 'Consultar empresa'}).click();
  await page.getByRole('button', {name: 'CRM', exact: true}).click();
  return writes;
}

test('a seller creates a CRM opportunity and opens its quote in Sales', async ({page}) => {
  const writes = await fixture(page, 'seller');
  await page.getByLabel('ID de oportunidad').fill('41');
  await page.getByLabel('Título').fill(opportunity.title);
  await page.getByLabel('ID de cliente').fill('11');
  await page.getByLabel('ID de producto').fill('13');
  await page.getByLabel('Cantidad').fill('2');
  await page.getByLabel('Precio unitario USD').fill('10.25');
  await page.getByRole('button', {name: 'Crear oportunidad'}).click();
  await page.getByLabel('ID de la cotización').fill('101');
  await page.getByRole('button', {name: 'Generar cotización'}).click();
  await page.getByRole('button', {name: 'Abrir cotización', exact: true}).click();
  await expect(page.getByRole('heading', {name: 'Cotización 101', exact: true})).toBeVisible();
  await expect(page.getByRole('button', {name: 'Enviar a revisión'})).toBeVisible();
  expect(writes).toEqual([
    {id: 41, title: opportunity.title, customer_id: 11, product_id: 13, quantity: 2, unit_price_minor: 1025},
    {quotation_id: 101, expected_revision: 0},
  ]);
});

test('CRM hides write controls for viewers and clears state when scope changes', async ({page}) => {
  const writes = await fixture(page, 'viewer');
  await page.getByRole('button', {name: 'Abrir oportunidad 41'}).click();
  await expect(page.getByRole('heading', {name: 'Oportunidad 41', exact: true})).toBeVisible();
  await expect(page.getByRole('button', {name: 'Crear oportunidad'})).toHaveCount(0);
  await expect(page.getByRole('button', {name: 'Generar cotización'})).toHaveCount(0);
  await page.getByLabel('Empresa', {exact: true}).fill('2');
  await page.getByRole('button', {name: 'Consultar empresa'}).click();
  await expect(page.getByRole('alert')).toContainText('Acceso denegado');
  await expect(page.getByText(opportunity.title, {exact: true})).toHaveCount(0);
  expect(writes).toEqual([]);
});
