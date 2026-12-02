export default function DashboardLoading() {
  return (
    <div className="animate-pulse space-y-8">
      <div className="space-y-3">
        <div className="h-6 w-64 rounded-full bg-muted" />
        <div className="h-9 w-80 rounded-lg bg-muted" />
        <div className="h-4 w-full max-w-2xl rounded bg-muted" />
      </div>

      <div className="grid gap-4 md:grid-cols-2">
        {[0, 1].map((index) => (
          <div
            key={index}
            className="space-y-4 rounded-2xl border border-border bg-card p-6"
          >
            <div className="h-5 w-32 rounded bg-muted" />
            <div className="h-4 w-48 rounded bg-muted" />
            <div className="h-16 w-full rounded-lg bg-muted" />
            <div className="h-16 w-full rounded-lg bg-muted" />
          </div>
        ))}
      </div>
    </div>
  );
}
