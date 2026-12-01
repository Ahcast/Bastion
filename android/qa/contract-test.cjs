const assert=require('node:assert/strict'),fs=require('node:fs'),path=require('node:path');
const root=path.resolve(__dirname,'../..'),asset=path.join(root,'android/app/src/main/assets/contracts.json');
const before=fs.readFileSync(asset,'utf8');require('./generate-contract.cjs');assert.equal(fs.readFileSync(asset,'utf8'),before,'Regenerate native contracts after changing API metadata');
const data=JSON.parse(before),routes=fs.readdirSync(path.join(root,'crates/api/src')).filter(f=>f.endsWith('.rs')).flatMap(f=>[...fs.readFileSync(path.join(root,'crates/api/src',f),'utf8').matchAll(/"(\/api\/v1\/[^"\n]*)"/g)].map(m=>m[1]));
function schema(s,location){if(!s)return;if(s.properties){for(const k of s.required||[])assert.ok(s.properties[k],`${location}: required field ${k} has no editor`);for(const [k,v] of Object.entries(s.properties))schema(v,location+'.'+k);}if(s.items)schema(s.items,location+'[]');}
for(const o of data.operations){assert.ok(routes.some(r=>new RegExp('^'+r.replace(/[.*+?^$()|[\]\\]/g,'\\$&').replace(/\{[^}]+\}/g,'[^/]+')+'$').test(o.path)),o.path+' is not a registered API route');schema(o.body,o.path);}
for(const module of data.modules)assert.ok(data.operations.some(o=>o.module===module.id),module.id);
assert.equal(data.modules.length,12);
const smtp=data.operations.filter(o=>o.path==='/api/v1/settings/smtp');
assert.equal(smtp.length,1);assert.equal(smtp[0].method,'PUT');assert.equal(smtp[0].permission,'admin');
assert.equal(smtp[0].body['x-smtp-configuration'],true);
assert.deepEqual(smtp[0].body.required,['host','port','tls_mode']);
assert.equal(data.operations.some(o=>o.path.startsWith('/api/v1/settings/core/smtp.')),false,'Native SMTP must not edit partial settings');
for(const p of ['/api/v1/cotizaciones','/api/v1/facturas','/api/v1/ordenes-compra']){const body=data.operations.find(o=>o.path===p&&o.method==='POST').body;assert.ok((body.properties.items||body.properties.products).items.properties.description);}
console.log('PASS: native routes, required fields, document descriptions and reproducible contracts');
const {X509Certificate}=require('node:crypto');
const rootCert=new X509Certificate(fs.readFileSync(path.join(root,'android/app/src/main/res/raw/isrg_root_x1.pem')));
assert.equal(rootCert.fingerprint256.replaceAll(':','').toLowerCase(),'96bcec06264976f37460779acf28c5a7cfe8a3c0aae11a8ffcee05c0bddf08c6');
const security=fs.readFileSync(path.join(root,'android/app/src/main/res/xml/network_security_config.xml'),'utf8');
assert.match(security,/<domain includeSubdomains="false">api\.bastion\.castilloit\.net<\/domain>/);
assert.match(security,/<certificates src="system"/);
console.log('PASS: official public root fingerprint and API-only trust configuration');
