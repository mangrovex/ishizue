import {defineConfig,devices} from '@playwright/test';
export default defineConfig({
  testDir:'./tests',fullyParallel:false,workers:1,timeout:20000,
  reporter:'list',outputDir:'test-results',
  use:{baseURL:'http://127.0.0.1:5174',trace:'retain-on-failure',
    launchOptions:process.env.PW_CHROMIUM_PATH?{executablePath:process.env.PW_CHROMIUM_PATH,args:['--no-sandbox','--disable-dev-shm-usage']}:{}
  },
  projects:[{name:'chromium',use:{...devices['Desktop Chrome']}}],
  webServer:{command:'npm run test:serve',url:'http://127.0.0.1:5174',reuseExistingServer:false,
    env:{VITE_OIDC_ISSUER:'https://issuer.invalid',VITE_OIDC_CLIENT_ID:'fixture-spa',VITE_OIDC_SCOPE:'openid profile'}}
});
