import { defineConfig } from 'vite';
// No proxy: tests intercept requests locally and cannot reach the real gateway.
export default defineConfig({ server:{host:'127.0.0.1',strictPort:true} });
