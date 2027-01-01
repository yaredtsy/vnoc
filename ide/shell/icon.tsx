/** A codicon, from the font the pages have (`codicons.css`, made by the build). */
export function Icon({ name }: { name: string }) {
  return <span className={`codicon codicon-${name}`} aria-hidden="true" />;
}
