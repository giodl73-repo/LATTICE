import {test,expect} from '@playwright/test';
test('actual WASM steps typed events, obligations, filters and shared replay',async({page})=>{
 const errors=[];page.on('pageerror',e=>errors.push(e.message));const wasm=page.waitForResponse(r=>r.url().endsWith('.wasm'));await page.goto('/WITNESS/');expect((await wasm).status()).toBe(200);await expect(page.locator('#events')).toHaveText('0');await expect(page.locator('#back')).toBeDisabled();
 await page.locator('#step').evaluate(e=>{e.value='4';e.dispatchEvent(new Event('input'));});await expect(page.locator('#validation')).toHaveText('Validation owed');await expect(page.locator('#sources')).toHaveText('3');await page.locator('#filter').selectOption('sources');await expect(page.locator('#timeline li')).toHaveCount(2);
 await page.locator('#share').click();await page.reload();await expect(page.locator('#validation')).toHaveText('Validation owed');await page.locator('#next').click();await expect(page.locator('#validation')).toHaveText('Validation attached');
 await page.locator('#step').evaluate(e=>{e.value='7';e.dispatchEvent(new Event('input'));});await expect(page.locator('#checkpoint')).toContainText('sample:resumed');const download=page.waitForEvent('download');await page.locator('#export').click();expect((await download).suggestedFilename()).toBe('witness-public-frame.json');expect(errors).toEqual([]);
});
test('mobile query bounds and friendly WASM failure',async({page})=>{await page.setViewportSize({width:390,height:844});await page.goto('/WITNESS/?step=999');await expect(page.locator('#events')).toHaveText('0');expect(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth)).toBeTruthy();await page.route('**/*.wasm',r=>r.fulfill({status:503,body:'unavailable'}));await page.reload();await expect(page.locator('#status')).toContainText('could not load');await expect(page.locator('#export')).toBeDisabled();});

test('LATTICE result travels beside the replay without resolving validation owed', async ({page}) => {
 const result = {
  schema:'lattice.browser.v1', synthetic:true, operation:'join', budget:4,
  result:{receipts:[], cut_hash:'lattice-stable-v1:0123456789abcdef',
   receipt_hash:'lattice-stable-v1:0123456789abcdef'}
 };
 await page.goto('/WITNESS/?step=4');
 await expect(page.locator('#validation')).toHaveText('Validation owed');
 await page.locator('#lattice-handoff summary').press('Enter');
 const input=page.locator('#lattice-file');
 const output=page.locator('#lattice-export');
 await input.setInputFiles({name:'lattice.json',mimeType:'application/json',buffer:Buffer.from(JSON.stringify(result))});
 await expect(output).toBeEnabled();
 const [download]=await Promise.all([page.waitForEvent('download'),output.click()]);
 const stream=await download.createReadStream();
 const chunks=[];
 for await(const chunk of stream)chunks.push(chunk);
 const handoff=JSON.parse(Buffer.concat(chunks).toString('utf8'));
 expect(handoff.schema).toBe('witness.lattice-handoff.v1');
 expect(handoff.lattice_result).toEqual(result);
 expect(handoff.frame.validation_owed).toBe(true);
 await input.setInputFiles({name:'wrong.json',mimeType:'application/json',buffer:Buffer.from('{}')});
 await expect(page.locator('#lattice-status')).toContainText('Choose a synthetic algebra result');
 await expect(output).toBeDisabled();
 await expect(page.locator('#validation')).toHaveText('Validation owed');
 await page.locator('#lattice-clear').click();
 await expect(page.locator('#lattice-status')).toBeEmpty();
});
