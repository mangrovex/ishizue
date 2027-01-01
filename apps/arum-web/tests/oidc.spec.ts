import {test,expect} from '@playwright/test';
test('production entry asks issuer for authorization code with PKCE S256',async({page})=>{
  await page.route('https://issuer.invalid/.well-known/openid-configuration',r=>r.fulfill({status:200,headers:{'access-control-allow-origin':'*'},json:{issuer:'https://issuer.invalid',authorization_endpoint:'https://issuer.invalid/authorize',token_endpoint:'https://issuer.invalid/token',jwks_uri:'https://issuer.invalid/jwks',response_types_supported:['code'],subject_types_supported:['public'],id_token_signing_alg_values_supported:['RS256'],code_challenge_methods_supported:['S256']}}));
  let authorization:URL|undefined;
  await page.route('https://issuer.invalid/authorize?**',r=>{authorization=new URL(r.request().url());return r.fulfill({status:200,body:'Fixture only'});});
  await page.goto('/');await page.getByRole('button',{name:'Iniciar sesión'}).click();
  await expect.poll(()=>authorization?.searchParams.get('response_type')).toBe('code');
  expect(authorization?.searchParams.get('code_challenge_method')).toBe('S256');expect(authorization?.searchParams.get('code_challenge')?.length).toBeGreaterThan(30);
  expect(authorization?.searchParams.get('state')).toBeTruthy();expect(authorization?.searchParams.get('redirect_uri')).toBe('http://127.0.0.1:5174/auth/callback');
});
test('callback without prior state fails closed and cleans query',async({page})=>{
  await page.goto('/auth/callback?code=fake&state=unknown');await expect(page.getByRole('alert')).toContainText('No se pudo iniciar');await expect(page).toHaveURL('http://127.0.0.1:5174/');
});
