// Điều khiển giao diện ngay trong cửa sổ ứng dụng qua cổng gỡ lỗi của WebView2.
import { chromium } from 'playwright-core';
import { existsSync, readdirSync } from 'node:fs';
import { homedir } from 'node:os';
import { execFileSync } from 'node:child_process';
const [, , step, out, version] = process.argv, url = 'http://127.0.0.1:8686';
const need = (ok, what) => { if (!ok) throw new Error('HỎNG ' + what); console.log('ĐẠT ', what); };
const wait = ms => new Promise(r => setTimeout(r, ms));
async function until(what, f, sec = 30) { for (let i = 0; i < sec * 4; i++) { try { const v = await f(); if (v) return v; } catch { /* chưa xong */ } await wait(250); } throw new Error(`HỎNG quá ${sec}s: ${what}`); }

const b = await until('nối WebView2', () => chromium.connectOverCDP('http://127.0.0.1:9222'));
const ctx = b.contexts()[0], pages = () => ctx.pages().filter(p => p.url().startsWith(url));
const p = await until('có trang', () => pages()[0]);
p.setDefaultTimeout(15000);
const shot = (n, q = p) => q.screenshot({ path: `${out}/${n}.png` });

if (step === 'lam-viec') {
  await p.waitForLoadState();
  await p.click('[data-act=new]'); await p.waitForURL(/bao-gia\/\d+/);
  await p.fill('[data-k="customer.name"]', 'Khách Thử Cửa Sổ'); await p.keyboard.press('Tab');
  await until('đã lưu', async () => (await p.textContent('#saved')).startsWith('Đã lưu'));
  need(true, 'lập báo giá trong cửa sổ');
  await shot('trang-bao-gia');
  await p.click('text=Xem & in PDF');
  const q = await until('cửa sổ in', () => pages().find(x => x.url().endsWith('/in')));
  await q.waitForLoadState(); need(pages().length === 2, 'trang in mở ở cửa sổ thứ hai của phần mềm');
  await shot('trang-in', q);
  // Đóng cửa sổ trên cùng như bấm nút X.
  execFileSync('powershell', ['-NoProfile', '-Command', '(Get-Process baogia).CloseMainWindow()']);
  await until('đóng cửa sổ in', () => pages().length === 1);
  need(!p.isClosed(), 'đóng cửa sổ in, cửa sổ chính vẫn còn');
  // Playwright tự chuyển hướng tệp tải về; trả lại cách mặc định của ứng dụng.
  await (await b.newBrowserCDPSession()).send('Browser.setDownloadBehavior', { behavior: 'default' });
  await p.click('text=Tải Excel');
  const dl = homedir() + '\\Downloads';
  await until('tải Excel', () => existsSync(dl) && readdirSync(dl).some(f => /^Bao-gia-.*\.xlsx$/.test(f)));
  need(true, 'tải được Excel vào thư mục Tải xuống: ' + readdirSync(dl).join(', ')); await wait(500);
  await p.goto(url + '/'); await p.click('[data-act^="trash:"]');
  await p.waitForSelector('dialog.hoi[open]'); await shot('hop-hoi'); await p.click('dialog.hoi button:text-is("Thôi")');
  need(await p.locator('text=Khách Thử Cửa Sổ').count() > 0, 'hộp hỏi của phần mềm, bấm Thôi thì không xoá');
  await p.goto(url + '/thiet-ke'); await p.click('[data-act=sample]'); await p.waitForURL(/thiet-ke\/\d+/);
  await p.waitForSelector('canvas'); await wait(6000); await shot('thiet-ke-3d');
  need(await p.evaluate(() => !!document.createElement('canvas').getContext('webgl2')), 'vẽ được 3D');
  await p.goto(url + '/');
} else if (step === 'go-do') {
  // Gõ dở, chưa rời ô; tiếp đó cửa sổ bị đóng.
  await p.goto(url + '/bao-gia/1'); await p.fill('[data-k="customer.phone"]', '0988 000 111');
} else if (step === 'cap-nhat') {
  await p.goto(url + '/bao-gia/1');
  need(await p.inputValue('[data-k="customer.phone"]') === '0988 000 111', 'ô gõ dở được lưu khi đóng cửa sổ');
  await p.waitForSelector('#ban-moi', { timeout: 30000 }); need((await p.textContent('#ban-moi')).includes(version), 'tự báo có bản mới');
  await p.click('#ban-moi'); await p.waitForSelector('#cap-nhat button.primary'); await shot('cap-nhat');
  await p.click('#cap-nhat button.primary'); await p.click('dialog.hoi button.primary');
  need(true, 'bấm Cập nhật ngay');
}
await wait(300);
process.exit(0);
