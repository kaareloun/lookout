import { type ReactNode, useState } from "react";
import { createFileRoute } from "@tanstack/react-router";

export const Route = createFileRoute("/")({ component: Home });

const REPO = "https://github.com/kaareloun/lookout";

const INSTALL = [
  {
    id: "arch",
    label: "Arch Linux",
    note: "From the AUR. lookout builds from source instead.",
    command: "yay -S lookout-bin",
  },
  {
    id: "brew",
    label: "Homebrew",
    note: "macOS and Linux. Prebuilt, no Rust needed.",
    command: "brew tap kaareloun/lookout https://github.com/kaareloun/lookout\nbrew install lookout",
  },
  {
    id: "cargo",
    label: "Cargo",
    note: "Any platform with a current Rust.",
    command: "cargo install --git https://github.com/kaareloun/lookout",
  },
] as const;

const KEYS: [string[], string][] = [
  [["/"], "Filter by name, command, user or PID"],
  [["↑", "↓"], "Select a process"],
  [["Del"], "Terminate the selected process"],
  [["Shift", "Del"], "Kill it, when it does not listen"],
  [["Tab"], "Switch between list and tree"],
  [["Space"], "Pause, so the list holds still"],
  [["Esc"], "Clear the filter, then the selection"],
  [["Ctrl", "F"], "Filter, the other way"],
];

function Home() {
  return (
    <div className="min-h-screen bg-base font-sans">
      <Nav />
      <main>
        <Hero />
        <Features />
        <Themes />
        <Keys />
        <Install />
      </main>
      <Footer />
    </div>
  );
}

function Logo({ size = "size-8" }: { size?: string }) {
  return <img src="/favicon.svg" alt="" className={`${size} shrink-0`} />;
}

function Nav() {
  return (
    <header className="mx-auto flex max-w-6xl items-center justify-between px-6 py-6">
      <a href="/" className="flex items-center gap-3">
        <Logo />
        <span className="text-lg font-bold tracking-tight">Lookout</span>
      </a>
      <nav className="flex items-center gap-1 text-sm font-semibold text-subtle">
        <a href="#keys" className="hidden rounded-lg px-3 py-2 hover:bg-hl-low hover:text-text sm:block">
          Keys
        </a>
        <a href="#install" className="hidden rounded-lg px-3 py-2 hover:bg-hl-low hover:text-text sm:block">
          Install
        </a>
        <a
          href={REPO}
          className="ml-2 flex items-center gap-2 rounded-lg border border-hl-med bg-overlay px-3 py-2 text-text hover:bg-hl-med"
        >
          <GitHubIcon />
          GitHub
        </a>
      </nav>
    </header>
  );
}

function Hero() {
  return (
    <section className="mx-auto max-w-6xl px-6 pt-10 pb-20 sm:pt-16">
      <div className="max-w-3xl">
        <p className="mb-6 inline-flex items-center gap-2 rounded-full bg-overlay px-3 py-1 font-mono text-xs text-subtle">
          <span className="size-2 rounded-full bg-foam" />
          Linux and macOS · Free and open source
        </p>
        <h1 className="text-5xl leading-tight font-bold tracking-tight text-balance sm:text-6xl">
          htop, in a <span className="text-iris">window</span>.
        </h1>
        <p className="mt-6 max-w-2xl text-lg leading-relaxed text-subtle text-pretty">
          Lookout shows every core, memory, swap and load at a glance, and every process in a list you can filter,
          sort, see as a tree, and stop. One screen. Written in Rust.
        </p>
        <div className="mt-10 max-w-2xl">
          <InstallTabs />
        </div>
      </div>
      <Shot src="/screenshots/processes.png" alt="Lookout in Rosé Pine: CPU per core, memory, swap, load and the process list" className="mt-16" priority />
    </section>
  );
}

function InstallTabs() {
  const [active, setActive] = useState<(typeof INSTALL)[number]["id"]>("arch");
  const current = INSTALL.find((i) => i.id === active) ?? INSTALL[0];
  return (
    <div className="rounded-2xl bg-surface p-2 shadow-window ring-1 ring-hl-med">
      <div role="tablist" className="flex gap-1 p-1">
        {INSTALL.map((i) => (
          <button
            key={i.id}
            role="tab"
            aria-selected={i.id === active}
            onClick={() => setActive(i.id)}
            className={`rounded-lg px-3 py-1.5 text-sm font-semibold transition-colors ${
              i.id === active ? "bg-iris/15 text-iris" : "text-subtle hover:text-text"
            }`}
          >
            {i.label}
          </button>
        ))}
      </div>
      <Command text={current.command} />
      <p className="px-3 pt-1 pb-2 text-xs font-medium text-muted">{current.note}</p>
    </div>
  );
}

function Command({ text }: { text: string }) {
  const [copied, setCopied] = useState(false);
  const copy = async () => {
    await navigator.clipboard.writeText(text);
    setCopied(true);
    setTimeout(() => setCopied(false), 1600);
  };
  return (
    <div className="group relative mt-1 rounded-xl bg-base px-4 py-3.5 pr-20 ring-1 ring-hl-low">
      <pre className="overflow-x-auto font-mono text-sm leading-relaxed">
        {text.split("\n").map((line) => (
          <div key={line}>
            <span className="select-none text-muted">$ </span>
            {line}
          </div>
        ))}
      </pre>
      <button
        onClick={copy}
        aria-label="Copy the command"
        className="absolute top-2.5 right-2.5 rounded-md border border-hl-med bg-overlay px-2.5 py-1 text-xs font-semibold text-subtle hover:text-text"
      >
        {copied ? "Copied" : "Copy"}
      </button>
    </div>
  );
}

function Shot({ src, alt, className = "", priority = false }: { src: string; alt: string; className?: string; priority?: boolean }) {
  return (
    <figure className={`overflow-hidden rounded-2xl shadow-window ring-1 ring-hl-med ${className}`}>
      <img
        src={src}
        alt={alt}
        width={1360}
        height={860}
        loading={priority ? "eager" : "lazy"}
        className="block h-auto w-full"
      />
    </figure>
  );
}

const FEATURES = [
  {
    title: "Find it fast",
    body: "Type to filter by name, command line, user or PID. Click a column to sort. The busiest rows carry a small meter, so they stand out.",
    color: "text-iris",
    icon: <SearchIcon />,
  },
  {
    title: "See who started what",
    body: "Press Tab and every process nests under its parent. Press it again for the flat list.",
    color: "text-foam",
    icon: <TreeIcon />,
  },
  {
    title: "Stop it, safely",
    body: "Terminate asks a process to quit. Kill stops it at once. Both ask first, and both show what happened.",
    color: "text-love",
    icon: <StopIcon />,
  },
  {
    title: "Light on the machine",
    body: "A native Rust app. It samples every 1.5 seconds and draws only when something changes.",
    color: "text-gold",
    icon: <BoltIcon />,
  },
];

function Features() {
  return (
    <section className="border-y border-hl-low bg-surface">
      <div className="mx-auto grid max-w-6xl gap-x-12 gap-y-10 px-6 py-20 sm:grid-cols-2">
        {FEATURES.map((f) => (
          <div key={f.title} className="flex gap-4">
            <div className={`mt-0.5 flex size-10 shrink-0 items-center justify-center rounded-xl bg-overlay ${f.color}`}>
              {f.icon}
            </div>
            <div>
              <h2 className="text-lg font-semibold">{f.title}</h2>
              <p className="mt-2 leading-relaxed text-subtle">{f.body}</p>
            </div>
          </div>
        ))}
      </div>
    </section>
  );
}

const VARIANTS = [
  { name: "Rosé Pine", colors: ["#191724", "#c4a7e7", "#9ccfd8", "#eb6f92"] },
  { name: "Rosé Pine Moon", colors: ["#232136", "#c4a7e7", "#9ccfd8", "#eb6f92"] },
  { name: "Rosé Pine Dawn", colors: ["#faf4ed", "#907aa9", "#56949f", "#b4637a"] },
  { name: "Catppuccin Mocha", colors: ["#181825", "#cba6f7", "#94e2d5", "#f38ba8"] },
  { name: "Catppuccin Latte", colors: ["#e6e9ef", "#8839ef", "#179299", "#d20f39"] },
  { name: "Tokyo Night", colors: ["#16161e", "#bb9af7", "#7dcfff", "#f7768e"] },
  { name: "Gruvbox Dark", colors: ["#1d2021", "#d3869b", "#8ec07c", "#fb4934"] },
  { name: "Nord", colors: ["#2e3440", "#b48ead", "#88c0d0", "#bf616a"] },
  { name: "Dracula", colors: ["#21222c", "#bd93f9", "#8be9fd", "#ff5555"] },
];

function Themes() {
  return (
    <section className="mx-auto max-w-6xl px-6 py-24">
      <div className="grid items-end gap-10 lg:grid-cols-2">
        <div>
          <h2 className="text-3xl font-bold tracking-tight sm:text-4xl">Your theme, picked up.</h2>
          <p className="mt-4 max-w-xl text-lg leading-relaxed text-subtle text-pretty">
            Leave it on System and Lookout matches your desktop: a Rosé Pine, Catppuccin, Tokyo Night, Gruvbox, Nord
            or Dracula GTK theme picks the same palette. Anything else gets dark or light. Or pick one yourself.
          </p>
        </div>
        <ul className="flex flex-wrap gap-3 lg:justify-end">
          {VARIANTS.map((v) => (
            <li key={v.name} className="flex items-center gap-2.5 rounded-xl bg-surface px-2.5 py-2 ring-1 ring-hl-med">
              <span className="flex h-7 items-center gap-1 rounded-md px-1.5 ring-1 ring-hl-med" style={{ background: v.colors[0] }}>
                {v.colors.slice(1).map((c) => (
                  <span key={c} className="size-2.5 rounded-full" style={{ background: c }} />
                ))}
              </span>
              <span className="text-sm font-semibold">{v.name}</span>
            </li>
          ))}
        </ul>
      </div>
      <div className="mt-14 grid gap-6 lg:grid-cols-2">
        <Shot src="/screenshots/tree.png" alt="The tree view in Catppuccin Latte, with a process selected" />
        <Shot src="/screenshots/themes.png" alt="The theme menu, with System and nine palettes" />
      </div>
    </section>
  );
}

function Kbd({ k }: { k: string }) {
  return (
    <kbd className="inline-flex min-w-8 justify-center rounded-md border border-hl-med bg-overlay px-2 py-1 font-mono text-xs font-medium text-subtle">
      {k}
    </kbd>
  );
}

function Keys() {
  return (
    <section id="keys" className="border-y border-hl-low bg-surface">
      <div className="mx-auto grid max-w-6xl gap-12 px-6 py-20 lg:grid-cols-3">
        <div>
          <h2 className="text-3xl font-bold tracking-tight">Keys first.</h2>
          <p className="mt-4 leading-relaxed text-subtle">
            Everything works with the mouse, and everything works without it. On a Mac, Backspace stands in for
            Delete.
          </p>
        </div>
        <dl className="grid gap-x-10 gap-y-4 sm:grid-cols-2 lg:col-span-2">
          {KEYS.map(([keys, what]) => (
            <div key={what} className="flex items-center gap-4">
              <dt className="flex w-28 shrink-0 gap-1.5">
                {keys.map((k) => (
                  <Kbd key={k} k={k} />
                ))}
              </dt>
              <dd className="text-sm font-medium">{what}</dd>
            </div>
          ))}
        </dl>
      </div>
    </section>
  );
}

function Install() {
  return (
    <section id="install" className="mx-auto max-w-6xl px-6 py-24">
      <h2 className="text-3xl font-bold tracking-tight sm:text-4xl">Install</h2>
      <p className="mt-4 max-w-xl text-lg text-subtle">Then run lookout, or open it from your app launcher.</p>
      <div className="mt-10 grid gap-4">
        {INSTALL.map((i) => (
          <div key={i.id} className="rounded-2xl bg-surface p-5 ring-1 ring-hl-med lg:flex lg:items-center lg:gap-8">
            <div className="mb-4 lg:mb-0 lg:w-64 lg:shrink-0">
              <h3 className="font-semibold">{i.label}</h3>
              <p className="mt-1 text-sm text-muted">{i.note}</p>
            </div>
            <div className="min-w-0 flex-1">
              <Command text={i.command} />
            </div>
          </div>
        ))}
      </div>
    </section>
  );
}

function Footer() {
  return (
    <footer className="border-t border-hl-low">
      <div className="mx-auto flex max-w-6xl flex-wrap items-center justify-between gap-4 px-6 py-8 text-sm text-muted">
        <div className="flex items-center gap-3">
          <Logo size="size-6" />
          <span>Lookout · MIT license</span>
        </div>
        <div className="flex gap-6 font-medium">
          <a href={REPO} className="hover:text-text">
            Source
          </a>
          <a href={`${REPO}/releases`} className="hover:text-text">
            Releases
          </a>
          <a href="https://rosepinetheme.com" className="hover:text-text">
            Rosé Pine
          </a>
        </div>
      </div>
    </footer>
  );
}

function Svg({ children }: { children: ReactNode }) {
  return (
    <svg viewBox="0 0 16 16" className="size-5" fill="none" stroke="currentColor" strokeWidth={1.5} strokeLinecap="round" strokeLinejoin="round" aria-hidden>
      {children}
    </svg>
  );
}

function SearchIcon() {
  return (
    <Svg>
      <circle cx="7" cy="7" r="4.25" />
      <path d="M10.2 10.2 13.5 13.5" />
    </Svg>
  );
}

function TreeIcon() {
  return (
    <Svg>
      <path d="M3 2.5v8.5h4M3 6.5h4" />
      <rect x="8" y="4.5" width="5.5" height="4" rx="1" />
      <rect x="8" y="9" width="5.5" height="4" rx="1" />
    </Svg>
  );
}

function StopIcon() {
  return (
    <Svg>
      <rect x="3.5" y="3.5" width="9" height="9" rx="1.5" />
    </Svg>
  );
}

function BoltIcon() {
  return (
    <Svg>
      <path d="M9 1.5 3.5 9H8l-1 5.5L12.5 7H8z" />
    </Svg>
  );
}

function GitHubIcon() {
  return (
    <svg viewBox="0 0 16 16" className="size-4" fill="currentColor" aria-hidden>
      <path d="M8 0C3.58 0 0 3.58 0 8c0 3.54 2.29 6.53 5.47 7.59.4.07.55-.17.55-.38 0-.19-.01-.82-.01-1.49-2.01.37-2.53-.49-2.69-.94-.09-.23-.48-.94-.82-1.13-.28-.15-.68-.52-.01-.53.63-.01 1.08.58 1.23.82.72 1.21 1.87.87 2.33.66.07-.52.28-.87.51-1.07-1.78-.2-3.64-.89-3.64-3.95 0-.87.31-1.59.82-2.15-.08-.2-.36-1.02.08-2.12 0 0 .67-.21 2.2.82.64-.18 1.32-.27 2-.27.68 0 1.36.09 2 .27 1.53-1.04 2.2-.82 2.2-.82.44 1.1.16 1.92.08 2.12.51.56.82 1.27.82 2.15 0 3.07-1.87 3.75-3.65 3.95.29.25.54.73.54 1.48 0 1.07-.01 1.93-.01 2.2 0 .21.15.46.55.38A8.013 8.013 0 0 0 16 8c0-4.42-3.58-8-8-8Z" />
    </svg>
  );
}
