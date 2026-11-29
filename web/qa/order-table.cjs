// Chromium layout regression using the built app and synthetic, read-only API data.
// NODE_PATH may point to an existing playwright-core installation.
const assert = require('node:assert/strict');
const fs = require('node:fs/promises');
const http = require('node:http');
const path = require('node:path');
const { chromium } = require('playwright-core');
const root = path.resolve(__dirname, '../dist');
const output = path.resolve(process.env.ORDER_TABLE_QA_OUTPUT || path.join(__dirname, '../../.tools/order-table-width/qa'));
const baseline = process.argv.includes('--baseline');
const types = { '.html': 'text/html', '.js': 'text/javascript', '.css': 'text/css', '.svg': 'image/svg+xml', '.woff2': 'font/woff2' };
const server = http.createServer(async (req, res) => {
  let name = decodeURIComponent(new URL(req.url, 'http://localhost').pathname);
  if (name === '/ordenes-compra') name = '/index.html';
  const file = path.resolve(root, '.' + name);
  if (!file.startsWith(root + path.sep)) { res.writeHead(403).end(); return; }
  try { res.setHeader('Content-Type', types[path.extname(file)] || 'application/octet-stream'); res.end(await fs.readFile(file)); }
  catch { res.writeHead(404).end(); }
});
async function main() {
  await fs.mkdir(output, { recursive: true });
  await new Promise(resolve => server.listen(0, '127.0.0.1', resolve));
  const browser = await chromium.launch({ headless: true, executablePath: process.env.QA_CHROME || 'C:/Program Files/Google/Chrome/Application/chrome.exe' });
  const evidence = [];
  try {
    for (const width of baseline ? [2560, 390] : [2560, 1920, 1440, 1024, 820, 800, 768, 640, 390, 320]) {
      const page = await browser.newPage({ viewport: { width, height: width < 640 ? 740 : 1000 }, isMobile: width < 640, hasTouch: width < 640 });
      const errors = [];
      page.on('pageerror', error => errors.push(error.message));
      await page.route('https://api.bastion.castilloit.net/**', async route => {
        assert.equal(route.request().method(), 'GET', 'layout checks must not write business data');
        const endpoint = new URL(route.request().url()).pathname;
        let data;
        if (endpoint.endsWith('/auth/csrf')) data = { csrf_token: 'synthetic' };
        else if (endpoint.endsWith('/bootstrap/status')) data = { setup_required: false };
        else if (endpoint.endsWith('/auth/me')) data = { user: { id: 1, name: 'Prueba de diseño', email: 'qa@example.invalid', role: 'Pruebas' } };
        else if (endpoint.endsWith('/auth/access')) data = { is_system_administrator: true, modules: ['ordenes_compra', 'facturas'].map(module_id => ({ module_id, display_name: module_id })), permissions: [] };
        else if (endpoint === '/api/v1/ordenes-compra') data = { items: [1, 2, 3].map(id => ({ id, version: 1, n_orders: 'OC-2026-00018' + id, n_bill: '000-001-01-0001234' + id, client_name: id === 1 ? 'Cliente de prueba con nombre comercial extenso y varias sucursales' : 'Cliente de prueba ' + id, order_date: '2026-11-28', total: '1234567.89', status: 'Pendiente' })), has_more: false };
        else throw Error('Unexpected synthetic endpoint: ' + endpoint);
        await route.fulfill({ status: 200, contentType: 'application/json', body: JSON.stringify(data), headers: { 'Access-Control-Allow-Origin': `http://127.0.0.1:${server.address().port}`, 'Access-Control-Allow-Credentials': 'true' } });
      });
      await page.goto(`http://127.0.0.1:${server.address().port}/ordenes-compra`);
      await page.locator('.order-list tbody tr').first().waitFor();
      const check = async sidebar => {
        const dimensions = await page.evaluate(() => {
          const main = document.querySelector('.main'), content = document.querySelector('.content'), wrapper = document.querySelector('.order-list .table-wrap'), table = wrapper.querySelector('table');
          const rect = element => { const r = element.getBoundingClientRect(); return { left: r.left, right: r.right, width: r.width }; };
          const style = getComputedStyle(content);
          return { viewport: innerWidth, pageWidth: document.documentElement.scrollWidth, main: rect(main), content: rect(content), padding: parseFloat(style.paddingLeft) + parseFloat(style.paddingRight), wrapper: rect(wrapper), wrapperClient: wrapper.clientWidth, wrapperScroll: wrapper.scrollWidth, table: rect(table), columns: table.querySelectorAll('thead th').length, visibleHeaders: [...table.querySelectorAll('thead th')].every(th => th.getBoundingClientRect().width > 0 && getComputedStyle(th).position !== 'absolute'), tableDisplay: getComputedStyle(table).display };
        });
        evidence.push({ width, sidebar, ...dimensions });
        if (!baseline) {
          assert.ok(dimensions.pageWidth <= width + 1, `page overflow at ${width}: ${JSON.stringify(dimensions)}`);
          assert.ok(Math.abs(dimensions.content.width - dimensions.main.width) <= 1, `content width cap at ${width}`);
          assert.ok(Math.abs(dimensions.wrapper.width - (dimensions.content.width - dimensions.padding)) <= 1, `wrapper does not fill content at ${width}`);
          assert.ok(dimensions.wrapper.left >= dimensions.main.left && dimensions.wrapper.right <= dimensions.main.right + 1);
          assert.equal(dimensions.columns, 7); assert.ok(dimensions.visibleHeaders); assert.equal(dimensions.tableDisplay, 'table');
          if (dimensions.wrapperClient < 900) assert.ok(dimensions.wrapperScroll > dimensions.wrapperClient, `missing local scroll at ${width}`);
          await page.locator('.order-list .table-wrap').evaluate(element => { element.scrollLeft = element.scrollWidth; });
          await page.getByRole('button', { name: 'Acciones de OC-2026-000181', exact: true }).click();
          const menu = page.getByRole('menu'); await menu.waitFor();
          const popup = await menu.evaluate(element => { const r = element.getBoundingClientRect(); return { left: r.left, right: r.right, top: r.top, bottom: r.bottom, windowWidth: innerWidth, windowHeight: innerHeight, outsideTable: element.parentElement === document.body }; });
          assert.ok(popup.outsideTable, 'menu must escape the scroll container');
          assert.ok(popup.left >= 0 && popup.right <= popup.windowWidth && popup.top >= 0 && popup.bottom <= popup.windowHeight + 1, JSON.stringify(popup));
          await page.getByRole('menuitem', { name: 'Ver', exact: true }).hover();
          await page.screenshot({ path: path.join(output, `${width}-${sidebar}-actions.png`) });
          await page.keyboard.press('Escape');
          await page.locator('.order-list .table-wrap').evaluate(element => { element.scrollLeft = 0; });
        }
        await page.screenshot({ path: path.join(output, `${width}-${sidebar}.png`), fullPage: true });
        assert.deepEqual(errors, []);
      };
      await check(width > 800 ? 'sidebar-open' : 'sidebar-closed');
      if (width > 800) {
        await page.getByRole('button', { name: 'Ocultar menú lateral', exact: true }).click();
        await check('sidebar-collapsed');
      } else if (!baseline) {
        await page.getByRole('button', { name: 'Mostrar menú lateral', exact: true }).click();
        assert.equal(await page.locator('.main').evaluate(element => element.inert), true);
        assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth + 1));
        await page.screenshot({ path: path.join(output, `${width}-mobile-menu.png`) });
        await page.locator('.sidebar').getByRole('button', { name: 'Cerrar navegación', exact: true }).click();
      }
      await page.close();
    }
    await fs.writeFile(path.join(output, 'layout.json'), JSON.stringify(evidence, null, 2));
    console.log(JSON.stringify({ baseline, layouts: evidence.length, output, widths: [...new Set(evidence.map(item => item.width))] }));
  } finally { await browser.close(); await new Promise(resolve => server.close(resolve)); }
}
main().catch(error => { console.error(error); server.close(); process.exitCode = 1; });
