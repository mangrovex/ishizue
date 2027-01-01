import {InMemoryWebStorage, UserManager, WebStorageStateStore, type User} from 'oidc-client-ts';
export type Session={token:string;name:string};
export type Auth={
  init:()=>Promise<Session|null>;
  login:()=>Promise<void>;
  logout:()=>Promise<void>;
  onExpired:(fn:()=>void)=>()=>void;
};
export function createAuth():Auth{
  const issuer=import.meta.env.VITE_OIDC_ISSUER?.trim();
  const client=import.meta.env.VITE_OIDC_CLIENT_ID?.trim();
  if(!issuer||!client)throw new Error('Configura el proveedor OIDC en .env.local.');
  const url=new URL(issuer);
  if(url.protocol!=='https:'||url.username||url.password||url.search||url.hash)throw new Error('El emisor OIDC debe usar HTTPS sin credenciales ni parámetros.');
  const scope=import.meta.env.VITE_OIDC_SCOPE||'openid profile';
  if(!scope.split(/\s+/).includes('openid')||scope.split(/\s+/).includes('offline_access'))throw new Error('Scope OIDC no permitido.');
  const resource=import.meta.env.VITE_OIDC_RESOURCE?.trim();
  const manager=new UserManager({
    authority:issuer,client_id:client,redirect_uri:location.origin+'/auth/callback',
    response_type:'code',scope,disablePKCE:false,automaticSilentRenew:false,monitorSession:false,
    loadUserInfo:false,userStore:new WebStorageStateStore({store:new InMemoryWebStorage()}),
    stateStore:new WebStorageStateStore({store:sessionStorage}),
    ...(resource?{resource}:{}),
  });
  const toSession=(u:User|null):Session|null=>u&&!u.expired&&u.access_token&&u.token_type?.toLowerCase()==='bearer'
    ?{token:u.access_token,name:typeof u.profile.name==='string'?u.profile.name:'Usuario autenticado'}:null;
  return {
    async init(){
      if(location.pathname==='/auth/callback'){
        try{const u=await manager.signinRedirectCallback();const s=toSession(u);if(!s)throw new Error('Sin token utilizable.');return s;}
        catch{await manager.removeUser();throw new Error('No se pudo completar el inicio de sesión.');}
        finally{history.replaceState(null,'','/');}
      }
      return toSession(await manager.getUser());
    },
    async login(){await manager.clearStaleState();await manager.signinRedirect();},
    async logout(){await manager.removeUser();},
    onExpired(fn){manager.events.addAccessTokenExpired(fn);return ()=>manager.events.removeAccessTokenExpired(fn);}
  };
}
