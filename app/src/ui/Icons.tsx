function Stroke({ children }: { children: React.ReactNode }) {
  return (
    <svg viewBox="0 0 24 24" aria-hidden="true">
      {children}
    </svg>
  );
}

export function Gear() {
  return (
    <Stroke>
      <circle cx="12" cy="12" r="3" />
      <path d="M12 3v3M12 18v3M3 12h3M18 12h3M5.6 5.6l2.1 2.1M16.3 16.3l2.1 2.1M18.4 5.6l-2.1 2.1M7.7 16.3l-2.1 2.1" />
    </Stroke>
  );
}

export function Brush() {
  return (
    <Stroke>
      <path d="M12 3a9 9 0 1 0 0 18c1.1 0 1.7-.9 1.4-1.9-.4-1.1.3-2.1 1.5-2.1H17a4 4 0 0 0 4-4c0-5.5-4-10-9-10z" />
      <circle cx="7.5" cy="11" r="1" />
      <circle cx="10.5" cy="7" r="1" />
      <circle cx="15" cy="7.5" r="1" />
    </Stroke>
  );
}

export function Clock() {
  return (
    <Stroke>
      <circle cx="12" cy="12" r="9" />
      <path d="M12 7v5l3 2" />
    </Stroke>
  );
}

export function Vault() {
  return (
    <Stroke>
      <path d="M21 8v11a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8" />
      <path d="M1 3h22v5H1z" />
      <path d="M10 12h4" />
    </Stroke>
  );
}

export function Info() {
  return (
    <Stroke>
      <circle cx="12" cy="12" r="10" />
      <path d="M12 16v-4M12 8h.01" />
    </Stroke>
  );
}

export function Key() {
  return (
    <Stroke>
      <rect x="3" y="6" width="18" height="12" rx="3" />
      <path d="M7 10h.01M11 10h.01M15 10h.01M8 14h8" />
    </Stroke>
  );
}

export function Code() {
  return (
    <Stroke>
      <path d="M16 18l6-6-6-6M8 6l-6 6 6 6" />
    </Stroke>
  );
}

export function Gift() {
  return (
    <Stroke>
      <path d="M20 12v10H4V12M2 7h20v5H2zM12 22V7" />
      <path d="M12 7H7.5a2.5 2.5 0 0 1 0-5C11 2 12 7 12 7zM12 7h4.5a2.5 2.5 0 0 0 0-5C13 2 12 7 12 7z" />
    </Stroke>
  );
}

export function CloudOff() {
  return (
    <Stroke>
      <path d="M22.6 16.9A5 5 0 0 0 18 10h-1.3A8 8 0 0 0 4 7.4M1 1l22 22M16 16H8a4 4 0 0 1-.6-8" />
    </Stroke>
  );
}

export function Grip() {
  return (
    <Stroke>
      <path d="M9 6h.01M15 6h.01M9 12h.01M15 12h.01M9 18h.01M15 18h.01" />
    </Stroke>
  );
}

export function Up() {
  return (
    <Stroke>
      <path d="M6 15l6-6 6 6" />
    </Stroke>
  );
}

export function Down() {
  return (
    <Stroke>
      <path d="M6 9l6 6 6-6" />
    </Stroke>
  );
}

export function Cross() {
  return (
    <Stroke>
      <path d="M6 6l12 12M18 6L6 18" />
    </Stroke>
  );
}

export function Pencil() {
  return (
    <Stroke>
      <path d="M4 20h4L19 9l-4-4L4 16zM13 7l4 4" />
    </Stroke>
  );
}

export function Funnel() {
  return (
    <Stroke>
      <path d="M3 5h18l-7 8.5V20l-4-2v-4.5z" />
    </Stroke>
  );
}

export function Warn() {
  return (
    <Stroke>
      <path d="M12 3L1.8 20.5h20.4zM12 10v4.5M12 17.5h.01" />
    </Stroke>
  );
}

export function Bin() {
  return (
    <Stroke>
      <path d="M4 7h16M9.5 7V4.5h5V7M6.5 7l.8 12.5h9.4L17.5 7M10 11v5M14 11v5" />
    </Stroke>
  );
}

export function Check() {
  return (
    <Stroke>
      <path d="m5 12.5 4.5 4.5L19 7.5" />
    </Stroke>
  );
}

export function Newer() {
  return (
    <Stroke>
      <path d="M12 20V8M7 13l5-5 5 5M5 4h14" />
    </Stroke>
  );
}

export function Sliders() {
  return (
    <Stroke>
      <path d="M4 7h9M17 7h3M4 17h3M11 17h9" />
      <circle cx="15" cy="7" r="2" />
      <circle cx="9" cy="17" r="2" />
    </Stroke>
  );
}
