import { Game } from './generated/ebbstreet_web';

const prefix = 'ebbstreet|' + location.pathname + '|save|';
const byId = (id: string) => document.getElementById(id)!;

export function bindSaves(read: () => Game, pause: () => void, replace: (city: Game) => void) {
  const library = byId('library') as HTMLDialogElement;
  const message = byId('message');
  let saved = read().save();

  function snapshot() {
    const city = read();
    const text = city.save();
    const key = prefix + Date.now() + '|' + crypto.randomUUID();
    localStorage.setItem(key, text);
    saved = text;
  }

  function change(next: Game) {
    try {
      if (saved !== read().save()) snapshot();
    } catch {
      next.free();
      throw new Error('Could not preserve this city. Make space for a local save first.');
    }
    replace(next);
    saved = next.save();
    library.close();
  }

  function refresh() {
    const list = byId('history');
    list.replaceChildren();
    const keys = Object.keys(localStorage).filter(key => key.startsWith(prefix)).sort().reverse();
    for (const key of keys) {
      const row = document.createElement('li');
      const label = document.createElement('span');
      const stamp = Number(key.slice(prefix.length).split('|')[0]);
      label.textContent = new Date(stamp).toLocaleString();
      const load = document.createElement('button');
      load.textContent = 'Load';
      load.onclick = () => {
        try {
          change(Game.load(localStorage.getItem(key) ?? ''));
        } catch (error) { message.textContent = String(error); }
      };
      const remove = document.createElement('button');
      remove.textContent = 'Delete';
      remove.onclick = () => {
        if (confirm('Permanently delete this saved copy?')) {
          localStorage.removeItem(key);
          refresh();
        }
      };
      row.append(label, load, remove);
      list.append(row);
    }
  }

  byId('saves').onclick = () => {
    pause();
    library.showModal();
    byId('hash').textContent = 'State ' + read().hash() + ' · Tick ' + read().tick();
    message.textContent = '';
    try { refresh(); } catch { message.textContent = 'Local storage is unavailable.'; }
  };
  byId('copy').onclick = () => {
    try {
      snapshot();
      refresh();
      message.textContent = 'Saved locally.';
    } catch { message.textContent = 'Unable to save. Check browser storage permissions and space.'; }
  };
  byId('restart').onclick = () => {
    try { change(Game.start()); } catch (error) { message.textContent = String(error); }
  };
  byId('export').onclick = () => {
    const link = document.createElement('a');
    link.download = `Bellwether-Cut-${read().hash()}.json`;
    link.href = URL.createObjectURL(new Blob([read().save()], { type: 'application/json' }));
    link.click();
    setTimeout(() => URL.revokeObjectURL(link.href), 1000);
  };
  const input = byId('file') as HTMLInputElement;
  byId('open').onclick = () => input.click();
  input.onchange = async () => {
    const file = input.files?.[0];
    if (!file) return;
    input.value = '';
    if (file.size > 4 * 1024 * 1024) {
      message.textContent = 'Save files must be 4 MiB or smaller.';
      return;
    }
    library.inert = true;
    try {
      const text = await file.text();
      if (library.open) {
        change(Game.load(text));
        saved = ''; // Preserve imported cities locally before switching to another city.
      }
    } catch (error) {
      message.textContent = String(error);
    } finally { library.inert = false; }
  };
}
