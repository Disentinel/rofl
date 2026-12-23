interface CardProps { title: string; previous?: number; onDelete?: () => void }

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
        previous={1} // !prop_ignored
      />
      <Rest title="c" previous={1} />
    </main>
  );
}
