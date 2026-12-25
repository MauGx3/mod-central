import { useEffect, useRef, useState, type FormEvent } from "react";

interface Props {
  onAdd: (name: string) => Promise<void>;
  onClose: () => void;
}

export function AddGameDialog({ onAdd, onClose }: Props) {
  const dialog = useRef<HTMLDialogElement>(null);
  const [name, setName] = useState("");
  const [error, setError] = useState("");
  const [saving, setSaving] = useState(false);

  useEffect(() => {
    if (!dialog.current!.open) dialog.current!.showModal();
  }, []);

  async function submit(event: FormEvent) {
    event.preventDefault();
    if (!name.trim()) return setError("Enter the game's name.");
    setSaving(true);
    setError("");
    try {
      await onAdd(name.trim());
      dialog.current?.close();
    } catch (reason) {
      setError(String(reason));
      setSaving(false);
    }
  }

  return (
    <dialog ref={dialog} onClose={onClose} aria-labelledby="add-title">
      <form onSubmit={submit} noValidate>
        <h2 id="add-title">Add a game</h2>
        <label>
          Name
          <input type="text" value={name} maxLength={200} autoFocus onChange={(e) => setName(e.target.value)} />
        </label>
        <p className="muted">Use the full title so mod pages can be matched.</p>
        {error && (
          <p role="alert" className="error">
            {error}
          </p>
        )}
        <div className="actions">
          <button type="button" onClick={() => dialog.current?.close()}>
            Cancel
          </button>
          <button type="submit" className="primary" disabled={saving}>
            Add game
          </button>
        </div>
      </form>
    </dialog>
  );
}
