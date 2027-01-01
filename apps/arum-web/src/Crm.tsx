import {useEffect, useRef, useState, type FormEvent} from 'react';
import {Api, ApiError, cents, currency, integer, type Opportunity, type Role, type Scope} from './api';

export function Crm({api, scope, role, onUnauthorized, onQuote}: {
  api: Api;
  scope: Scope;
  role: Role;
  onUnauthorized: () => void;
  onQuote?: (id: number) => void;
}) {
  const request = useRef<AbortController | null>(null);
  const [items, setItems] = useState<Opportunity[]>([]);
  const [next, setNext] = useState<number | null>(null);
  const [selected, setSelected] = useState<Opportunity | null>(null);
  const [quotationId, setQuotationId] = useState('');
  const [busy, setBusy] = useState(true);
  const [allowed, setAllowed] = useState(false);
  const [error, setError] = useState('');

  function fail(reason: unknown) {
    if (reason instanceof ApiError && reason.status === 401) {
      onUnauthorized();
      return;
    }
    if (reason instanceof ApiError && reason.status === 403) {
      setAllowed(false);
      setSelected(null);
      setItems([]);
      setNext(null);
    }
    setError(reason instanceof Error ? reason.message : 'No se pudo completar la operación.');
  }

  async function load(after: number, signal: AbortSignal) {
    const page = await api.opportunities(scope, after, signal);
    if (signal.aborted) return;
    setItems(page.items);
    setNext(page.next_after);
    setAllowed(true);
  }

  useEffect(() => {
    const controller = new AbortController();
    request.current = controller;
    setBusy(true);
    void load(0, controller.signal).catch(reason => {
      if (!controller.signal.aborted) fail(reason);
    }).finally(() => {
      if (!controller.signal.aborted) setBusy(false);
    });
    return () => controller.abort();
  }, [api, scope]);

  async function run(work: (signal: AbortSignal) => Promise<void>) {
    const signal = request.current?.signal;
    if (busy || !signal || signal.aborted) return;
    setError('');
    setBusy(true);
    try {
      await work(signal);
    } catch (reason) {
      if (!signal.aborted) fail(reason);
    } finally {
      if (!signal.aborted) setBusy(false);
    }
  }

  function select(item: Opportunity | null) {
    setSelected(item);
    setQuotationId('');
  }

  function create(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    const form = event.currentTarget;
    const input = new FormData(form);
    const value = (name: string) => String(input.get(name) ?? '');
    void run(async signal => {
      const item = await api.createOpportunity(scope, {
        id: integer(value('id')), title: value('title').trim(),
        customer_id: integer(value('customer')), product_id: integer(value('product')),
        quantity: integer(value('quantity')), unit_price_minor: cents(value('price')),
      }, signal);
      if (signal.aborted) return;
      form.reset();
      select(item);
      await load(0, signal);
    });
  }

  function convert(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!selected) return;
    void run(async signal => {
      const converted = await api.convertOpportunity(scope, selected, integer(quotationId), signal);
      if (signal.aborted) return;
      select(converted);
      setItems(current => current.map(item => item.id === converted.id ? converted : item));
    });
  }

  return <>
    <section className="card">
      <div className="section-heading">
        <h2>Oportunidades</h2>
        <button disabled={busy} onClick={() => void run(async signal => {
          select(null);
          await load(0, signal);
        })}>Actualizar oportunidades</button>
      </div>
      {busy && <p role="status" className="notice">Consultando CRM…</p>}
      {error && <p role="alert" className="error">{error}</p>}
      {allowed && <>
        <div className="table-wrap">
          <table>
            <thead><tr><th>ID</th><th>Oportunidad</th><th>Total</th><th>Cotización</th><th>Detalle</th></tr></thead>
            <tbody>{items.map(item => <tr key={item.id}>
              <td>{item.id}</td><td>{item.title}</td><td>{currency(item.quantity * item.unit_price_minor)}</td>
              <td>{item.quotation_id ?? 'Pendiente'}</td>
              <td><button disabled={busy} onClick={() => select(item)}>Abrir oportunidad {item.id}</button></td>
            </tr>)}</tbody>
          </table>
          {items.length === 0 && <p className="empty">No hay oportunidades.</p>}
        </div>
        <div className="pagination">
          <button disabled={busy || next === null} onClick={() => void run(async signal => {
            if (next === null) return;
            select(null);
            await load(next, signal);
          })}>Siguiente página de oportunidades</button>
        </div>
      </>}
    </section>
    {selected && <section className="card">
      <h2>Oportunidad {selected.id}</h2>
      <p>{selected.title} · Cliente {selected.customer_id} · Producto {selected.product_id}</p>
      <p>{selected.quantity} × {currency(selected.unit_price_minor)} USD</p>
      {selected.quotation_id !== null
        ? <div className="heading-actions"><span>Cotización {selected.quotation_id}</span>
            {onQuote && <button disabled={busy} onClick={() => onQuote(selected.quotation_id!)}>Abrir cotización</button>}
          </div>
        : role === 'seller' && <form className="heading-actions" onSubmit={convert}>
            <label>ID de la cotización<input inputMode="numeric" required value={quotationId}
              onChange={event => setQuotationId(event.target.value)}/></label>
            <button className="primary" disabled={busy}>Generar cotización</button>
          </form>}
    </section>}
    {allowed && role === 'seller' && <section className="card">
      <h2>Nueva oportunidad</h2>
      <form className="form-grid" onSubmit={create}>
        <label>ID de oportunidad<input name="id" inputMode="numeric" required/></label>
        <label>Título<input name="title" maxLength={160} required/></label>
        <label>ID de cliente<input name="customer" inputMode="numeric" required/></label>
        <label>ID de producto<input name="product" inputMode="numeric" required/></label>
        <label>Cantidad<input name="quantity" inputMode="numeric" required/></label>
        <label>Precio unitario USD<input name="price" inputMode="decimal" required/></label>
        <button className="primary" disabled={busy}>Crear oportunidad</button>
      </form>
    </section>}
  </>;
}
