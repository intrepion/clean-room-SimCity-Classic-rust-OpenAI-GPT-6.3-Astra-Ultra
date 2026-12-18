interface Snapshot {
  save(): string;
  free(): void;
  tick(): bigint;
  hash(): string;
}

const byId = (id: string) => document.getElementById(id)!;

export function bindSaves<T extends Snapshot>(
  read: () => T, pause: () => void, replace: (city: T) => void,
  format: {start(): T; load(text: string): T}, mode: 'town' | 'challenge',
) {
  // Keep the old challenge namespace when the game moves under challenge/.
  const base = new URL('../', location.href).pathname;
  const prefix = mode === 'town'
    ? 'ebbstreet|' + new URL('./', location.href).pathname + '|town|'
    : 'ebbstreet|' + base + '|save|';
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

  // Internal navigation can unload the game just as surely as a new city.
  for (const link of document.querySelectorAll<HTMLAnchorElement>('a[data-mode]')) {
    link.addEventListener('click', event => {
      if (event.ctrlKey || event.metaKey || event.shiftKey) return;
      pause();
      try {
        if (saved !== read().save()) snapshot();
      } catch {
        event.preventDefault();
        window.alert('Unable to save locally. Export your city or make space before switching modes.');
      }
    });
  }

  function change(next: T) {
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
          change(format.load(localStorage.getItem(key) ?? ''));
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
    try { change(format.start()); } catch (error) { message.textContent = String(error); }
  };
  byId('export').onclick = () => {
    const link = document.createElement('a');
    link.download = `${mode === 'town' ? 'Ebbstreet' : 'Bellwether-Cut'}-${read().hash()}.json`;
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
        change(format.load(text));
        saved = ''; // Preserve imported cities locally before switching to another city.
      }
    } catch (error) {
      message.textContent = String(error);
    } finally { library.inert = false; }
  };
  return change;
}
