import { cpSync, copyFileSync, mkdirSync } from 'node:fs';

mkdirSync('desktop-runtime/client', { recursive: true });
cpSync('client/dist', 'desktop-runtime/client/dist', { recursive: true });
copyFileSync('.env', 'desktop-runtime/.env');
console.log('client/dist and .env copied to desktop-runtime');
