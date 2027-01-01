import {createRoot} from 'react-dom/client';
import {App} from '../src/App';
import type {Auth} from '../src/auth';
import '../src/style.css';
// Test entry only; synthetic identity never used by production entry point or real gateway.
const auth:Auth={
  init:async()=>({name:'Usuario de pruebas',token:'fixture-token-not-a-jwt'}),
  login:async()=>{},logout:async()=>{},onExpired:()=>()=>{},
};
createRoot(document.getElementById('root')!).render(<App auth={auth}/>);
