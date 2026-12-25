const icon = (path: string) => (
  <svg viewBox="0 0 16 16" width="14" height="14" aria-hidden="true" fill="none" stroke="currentColor" strokeWidth="1.5">
    <path d={path} />
  </svg>
);

export const OpenIcon = () => icon("M9 3h4v4M13 3 7 9M11 9.5V13H3V5h3.5");
export const SearchIcon = () => icon("M7 11.5a4.5 4.5 0 1 0 0-9 4.5 4.5 0 0 0 0 9ZM10.3 10.3 14 14");
