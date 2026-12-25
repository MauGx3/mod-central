import { useRef, useState } from "react";
import { SECTION_NAMES, type Prefs } from "./prefs";

function Choice<T extends string>({
  legend,
  value,
  options,
  onChange,
}: {
  legend: string;
  value: T;
  options: [T, string][];
  onChange: (value: T) => void;
}) {
  return (
    <div className="choice" role="radiogroup" aria-labelledby={`choice-${legend}`}>
      <span id={`choice-${legend}`} className="choice-name">
        {legend}
      </span>
      {options.map(([option, label]) => (
        <label key={option}>
          <input type="radio" name={legend} checked={value === option} onChange={() => onChange(option)} />
          <span className="segment">{label}</span>
        </label>
      ))}
    </div>
  );
}

export function ViewBar({ prefs, onChange }: { prefs: Prefs; onChange: (prefs: Prefs) => void }) {
  const [open, setOpen] = useState(false);
  const { sections } = prefs;
  const toggle = useRef<HTMLButtonElement>(null);

  function move(from: number, by: number) {
    const next = [...sections];
    const [moved] = next.splice(from, 1);
    next.splice(from + by, 0, moved);
    onChange({ ...prefs, sections: next });
  }

  return (
    <div className="viewbar" role="group" aria-label="View">
      <Choice
        legend="Theme"
        value={prefs.theme}
        options={[
          ["system", "System"],
          ["day", "Day"],
          ["night", "Night"],
        ]}
        onChange={(theme) => onChange({ ...prefs, theme })}
      />
      <Choice
        legend="Density"
        value={prefs.density}
        options={[
          ["comfortable", "Comfortable"],
          ["compact", "Compact"],
        ]}
        onChange={(density) => onChange({ ...prefs, density })}
      />
      <div
        className="sections-menu"
        onKeyDown={(e) => {
          if (e.key !== "Escape" || !open) return;
          setOpen(false);
          toggle.current?.focus();
        }}
      >
        <button ref={toggle} aria-expanded={open} aria-controls="sections-panel" onClick={() => setOpen(!open)}>
          Sections
        </button>
        {open && (
          <ul id="sections-panel" className="panel">
            {sections.map((section, i) => {
              const name = SECTION_NAMES[section.id];
              return (
                <li key={section.id}>
                  <label>
                    <input
                      type="checkbox"
                      checked={section.visible}
                      onChange={() =>
                        onChange({
                          ...prefs,
                          sections: sections.map((s) => (s === section ? { ...s, visible: !s.visible } : s)),
                        })
                      }
                    />
                    {name}
                  </label>
                  {/* aria-disabled keeps focus on the button when a section reaches an end. */}
                  <button aria-label={`Move ${name} up`} aria-disabled={i === 0} onClick={() => i > 0 && move(i, -1)}>
                    ↑
                  </button>
                  <button
                    aria-label={`Move ${name} down`}
                    aria-disabled={i === sections.length - 1}
                    onClick={() => i < sections.length - 1 && move(i, 1)}
                  >
                    ↓
                  </button>
                </li>
              );
            })}
          </ul>
        )}
      </div>
    </div>
  );
}
