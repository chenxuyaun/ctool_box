interface EmptyStateProps {
  icon: string;
  title: string;
  description?: string;
}

export function EmptyState({ icon, title, description }: EmptyStateProps) {
  return (
    <div className="rounded-lg border border-dashed border-gray-300 dark:border-gray-600 p-12 text-center">
      <span className="text-4xl">{icon}</span>
      <p className="mt-3 text-sm text-gray-500 dark:text-gray-400">{title}</p>
      {description && <p className="mt-1 text-xs text-gray-400 dark:text-gray-500">{description}</p>}
    </div>
  );
}
