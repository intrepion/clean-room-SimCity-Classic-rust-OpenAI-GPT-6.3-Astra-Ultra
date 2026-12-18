import { test, expect } from '@playwright/test';

const root = process.env.BASE_PATH || '/';
const button = (page, name) => page.getByRole('button', { name, exact: true });

test('open the city map first, with the bakery available separately', async ({ page }) => {
  await page.goto(root);
  await expect(page.getByLabel('City map', { exact: true })).toBeVisible({timeout:1500});
  await page.getByRole('link', { name: 'Bellwether Cut' }).click();
  await expect(page.getByRole('heading', { name: 'Bellwether Cut' })).toBeVisible();
  await page.getByRole('link', { name: 'City sandbox' }).click();
  await expect(page.getByLabel('City map', { exact: true })).toBeVisible();
});

async function tile(page,x,y) {
  const canvas=page.getByLabel('City map',{exact:true});
  const box=await canvas.boundingBox();
  return {x:box.x+(x-52+.5)*box.width/24,y:box.y+(y-57+.5)*box.height/15};
}

test('build a street and power station on empty land and grow a neighborhood',async ({page})=>{
  await page.goto(root);
  await button(page,'New city').click({timeout:2000});
  await button(page,'Start empty').click();
  await expect(page.getByLabel('Residents',{exact:true})).toHaveText('0');
  const build = async (name,x,y)=>{
    await button(page,name).click();
    const pt=await tile(page,x,y);
    await page.mouse.click(pt.x,pt.y);
  };
  await build('Power',55,59);
  await build('Road',55,60);
  await build('Homes',55,61);
  await expect(page.getByLabel('Treasury')).toHaveText('4,725');
  await button(page,'Next month').click();
  await expect(page.getByLabel('Residents',{exact:true})).toHaveText('20');
});

test('drag streets without gaps and inspect a tile after zooming and panning', async ({page})=>{
  await page.goto(root);
  await button(page,'New city').click();
  await button(page,'Start empty').click();
  await button(page,'Road').click();
  const a=await tile(page,54,60);
  const b=await tile(page,60,60);
  await page.mouse.move(a.x,a.y);
  await page.mouse.down();
  await page.mouse.move(b.x,b.y);
  await page.mouse.up();
  await expect(page.getByLabel('Treasury')).toHaveText('4,965');
  await button(page,'Zoom in').click();
  await button(page,'Pan').click();
  await page.mouse.move(a.x,a.y);
  await page.mouse.down();
  await page.mouse.move(b.x,b.y);
  await page.mouse.up();
  await expect(page.getByLabel('Treasury')).toHaveText('4,965');
  await button(page,'Inspect').click();
  const map=page.getByLabel('City map',{exact:true});
  await map.focus();
  await page.keyboard.press('ArrowRight');
  await page.keyboard.press('Enter');
  await expect(page.getByRole('status')).toContainText('·');
});

test('city finances and tax changes affect development as time runs',async ({page})=>{
  await page.goto(root);
  const residents=page.getByLabel('Residents',{exact:true});
  await expect(residents).toHaveText(/^[1-9]/);
  const before=Number((await residents.innerText()).replaceAll(',',''));
  await page.getByLabel('Tax rate').fill('19');
  await button(page,'16×').click();
  await button(page,'Play').click();
  await expect.poll(async()=>Number((await residents.innerText()).replaceAll(',',''))).toBeLessThan(before);
  await button(page,'Pause').click();
  await expect(page.getByLabel('Monthly balance')).not.toBeEmpty();
  await expect(page.getByLabel('Housing demand')).toBeVisible();
});

test('starting an empty map protects the old town and keeps it playable offline',async ({page,context})=>{
  await page.goto(root);
  const residents = page.getByLabel('Residents',{exact:true});
  await expect(residents).toHaveText(/^[1-9]/);
  await button(page,'Next month').click();
  const before=await residents.innerText();
  await button(page,'New city').click();
  await button(page,'Start empty').click();
  await button(page,'Saves').click();
  await button(page,'Load').click();
  await expect(residents).toHaveText(before);
  await expect.poll(()=>page.evaluate(()=>!!navigator.serviceWorker.controller),{timeout:12000}).toBe(true);
  await context.setOffline(true);
  await page.reload();
  await button(page,'Saves').click();
  await button(page,'Load').click();
  await expect(residents).toHaveText(before);
  await page.getByRole('link',{name:'Bellwether Cut'}).click();
  await expect(button(page,'Next tide')).toBeEnabled();
});

test('a phone can read the guide and zone a lot without horizontal scrolling',async ({browser})=>{
  const page=await browser.newPage({hasTouch:true,viewport:{width:390,height:844}});
  await page.goto(root);
  await button(page,'Field guide').tap();
  await expect(page.getByRole('heading',{name:'Growing your city'})).toBeVisible();
  await button(page,'Close').tap();
  await expect(button(page,'Homes')).toBeInViewport();
  await expect(button(page,'Play')).toBeInViewport();
  await button(page,'Homes').tap();
  const pt=await tile(page,65,63);
  await page.touchscreen.tap(pt.x,pt.y);
  await expect(page.getByRole('status')).toContainText('Homes');
  expect(await page.evaluate(()=>document.documentElement.scrollWidth)).toBeLessThanOrEqual(390);
  await page.close();
});

test('keep an unsaved town when switching to the challenge and back', async ({ page }) => {
  await page.goto(root);
  await button(page,'Next month').click();
  await page.getByRole('link',{name:'Bellwether Cut'}).click();
  await button(page,'Saves').click();
  await expect(button(page,'Load')).toHaveCount(0);
  await button(page,'Close').click();
  await page.getByRole('link',{name:'City sandbox'}).click();
  await button(page,'Saves').click();
  await button(page,'Load').click({ timeout: 1500 });
  await button(page,'Saves').click();
  await expect(page.getByText('State 944edcbbf16605ba · Tick 200')).toBeVisible();
});

test('the inspector follows real growth beyond a new bridge and warns when it breaks', async ({page})=>{
  await page.goto(root);
  async function use(name, x, y) {
    await button(page,name).click();
    const pt=await tile(page,x,y);
    await page.mouse.click(pt.x,pt.y);
  }
  for (let x=66;x<=68;x++) await use('Bridge',x,64);
  await use('Road',69,64);
  await use('Homes',69,63);
  await use('Inspect',69,63);
  const note=page.getByRole('status');
  await expect(note).toContainText('Ready to grow');
  await button(page,'Next month').click();
  await expect(note).toContainText('1/3',{timeout:1000});
  await use('Clear',67,64);
  await use('Inspect',69,63);
  await expect(note).toContainText('Street needs power');
  await button(page,'Next month').click();
  await expect(note).toContainText('0/3');
});

test('keyboard placement after a pan stays on the current screen', async ({ page }) => {
  await page.goto(root);
  await button(page,'New city').click();
  await button(page,'Start empty').click();
  await page.getByLabel('City map',{exact:true}).focus();
  for(let i=0; i<16; i++) await page.keyboard.press('Shift+ArrowRight');
  await page.keyboard.press('1');
  await page.keyboard.press('Enter');
  await expect(page.getByRole('status')).toContainText('80, 64',{timeout:900});
});

test('an unavailable map prevents blind edits and still allows export', async ({page}) => {
  await page.addInitScript(() => {
    Object.defineProperty(navigator,'gpu',{value:undefined});
    HTMLCanvasElement.prototype.getContext = () => null;
  });
  await page.goto(root);
  await expect(page.getByText(/Map unavailable/)).toBeVisible();
  const point=await tile(page,65,63);
  await page.mouse.click(point.x,point.y);
  await button(page,'Saves').click();
  await expect(page.getByText('State 3ecd6df0444a5b86 · Tick 150')).toBeVisible({timeout:1000});
  await expect(button(page,'Export')).toBeEnabled();
});

test('explicit index.html and the project root share local cities',async ({page, context})=>{
  await page.goto(root);
  await button(page,'Saves').click();
  await button(page,'Save a copy').click();
  await expect.poll(()=>page.evaluate(()=>!!navigator.serviceWorker.controller)).toBe(true);
  await context.setOffline(true);
  await page.goto(root+'index.html');
  await button(page,'Saves').click();
  await expect(button(page,'Load')).toBeEnabled({timeout:1000});
});
