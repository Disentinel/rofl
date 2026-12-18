import { useCallback, useEffect, useState } from 'react';

function Input({ value, onChange }) {
  useEffect(() => {
    onChange(value.trim());
  }, [value, onChange]);
  return <input value={value} readOnly />;
}

export function Looping() {
  const [form, setForm] = useState({ text: ' hi ' });
  return <Input value={form.text} onChange={(v) => setForm({ text: v })} />;
}

export function Settled() {
  const [form, setForm] = useState({ text: ' hi ' });
  const onChange = useCallback((v) => setForm({ text: v }), []);
  return <Input value={form.text} onChange={onChange} />;
}
