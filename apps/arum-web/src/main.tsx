import {createRoot} from 'react-dom/client';
import {App} from './App';
import {createAuth} from './auth';
import './style.css';
const root=createRoot(document.getElementById('root')!);
try{root.render(<App auth={createAuth()}/>);}
catch{root.render(<main className="login"><div className="brandmark">i</div><h1>ishizue</h1><p>Configura el emisor OIDC y el identificador de cliente en <code>.env.local</code> y reinicia el servidor.</p></main>);}
