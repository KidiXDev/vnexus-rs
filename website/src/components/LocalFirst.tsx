import { Folder } from 'lucide-react';

const PROMISES = [
  { title: 'No account', detail: 'Nothing to sign up for.' },
  { title: 'No telemetry', detail: 'It only goes online for game details, artwork, walkthroughs, downloads, updates, and your translator.' },
  { title: 'Streaming stays home', detail: 'Your phone connects straight to your PC on the local network, and only after you pair it.' },
  { title: 'Keys stay locked', detail: 'API keys are encrypted with Windows DPAPI.' },
] as const;

const DATA_FOLDERS = [
  {
    path: '%LOCALAPPDATA%\\com.kidixdev.vnexus.tauri',
    items: ['library.sqlite3', 'covers\\', 'locale-emulator\\'],
  },
  {
    path: '%APPDATA%\\com.kidixdev.vnexus.tauri',
    items: ['config.vnxcfg'],
  },
  {
    path: '%USERPROFILE%\\Pictures\\VNexus',
    items: ['Screenshots'],
  },
] as const;

export function LocalFirst() {
  return (
    <section id="local" className="mx-auto max-w-7xl scroll-mt-20 px-4 py-20 sm:px-6 sm:py-28 lg:px-8">
      <div className="grid grid-cols-1 gap-12 lg:grid-cols-12 lg:gap-10">
        <div className="min-w-0 lg:col-span-5">
          <h2 className="rule-wipe display text-4xl text-foreground sm:text-5xl">Your library lives on your PC.</h2>
          <p className="mt-5 max-w-lg text-base leading-relaxed text-muted-foreground">
            A native Windows app, not a web service. Everything sits in
            folders you control. Uninstalling never touches your games.
          </p>
          <dl className="mt-8 space-y-5">
            {PROMISES.map((promise) => (
              <div key={promise.title} className="border-t border-border pt-4">
                <dt className="font-semibold text-foreground">{promise.title}</dt>
                <dd className="mt-1 text-sm leading-relaxed text-muted-foreground">{promise.detail}</dd>
              </div>
            ))}
          </dl>
        </div>

        <div className="relative isolate min-w-0 lg:col-span-7 lg:pt-2">
          <div aria-hidden="true" className="screentone panel-tone absolute -top-6 -right-4 -z-10 h-56 w-2/3 sm:-right-6 lg:-right-8" />
          <div className="panel overflow-hidden">
            <p className="border-b border-border px-5 py-3 text-sm font-semibold text-foreground">
              Where your data lives
            </p>
            {DATA_FOLDERS.map((folder) => (
              <div key={folder.path} className="border-b border-border px-5 py-4 last:border-b-0">
                <p className="flex items-start gap-2 font-mono text-sm break-all text-accent-foreground sm:break-normal">
                  <Folder className="mt-0.5 size-4 shrink-0" aria-hidden="true" />
                  {folder.path}
                </p>
                <ul className="mt-2 space-y-1 pl-6 font-mono text-sm text-muted-foreground">
                  {folder.items.map((item) => (
                    <li key={item}>{item}</li>
                  ))}
                </ul>
              </div>
            ))}
          </div>
          <p className="mt-6 max-w-2xl text-sm leading-relaxed text-muted-foreground">
            Built with Tauri 2, Rust, SQLite, and React. Closing the window
            sends VNexus to the tray, using less memory while you read.
          </p>
        </div>
      </div>
    </section>
  );
}
