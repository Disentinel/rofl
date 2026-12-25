interface CardProps {
  title: string;
  previous?: number; // !aside(prop_ignored, tidying)
  onDelete?: () => void;
  error?: string; // !prop_ignored
}

export function Card({ title, onDelete }: CardProps) {
  return <button onClick={onDelete}>{title}</button>;
}

export function Rest({ title, ...rest }: CardProps) {
  return <button {...rest}>{title}</button>;
}

export function Page() {
  return (
    <main>
      <Card title="a" onDelete={() => {}} />
      <Card
        title="b"
        previous={1}
      />
      <Card title="d" previous={2} error="not saved" />
      <Rest title="c" previous={1} />
    </main>
  );
}
