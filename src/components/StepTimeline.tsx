interface Step {
  id: string;
  label: string;
  status: "pending" | "running" | "completed" | "failed";
}
interface StepTimelineProps {
  steps: Step[];
}

export function StepTimeline({ steps }: StepTimelineProps) {
  return (
    <div className="space-y-3">
      {steps.map((step, i) => (
        <div key={step.id} className="flex items-center gap-3">
          <div className={`w-6 h-6 rounded-full flex items-center justify-center text-xs font-bold
            ${step.status === "completed" ? "bg-green-500 text-white" :
              step.status === "running" ? "bg-blue-500 text-white animate-pulse" :
              step.status === "failed" ? "bg-red-500 text-white" :
              "bg-gray-200 text-gray-500 dark:bg-gray-700"}`}
          >
            {step.status === "completed" ? "✓" : step.status === "failed" ? "✗" : i + 1}
          </div>
          <span className={`text-sm ${step.status === "failed" ? "text-red-600 dark:text-red-400" : "text-gray-700 dark:text-gray-300"}`}>{step.label}</span>
        </div>
      ))}
    </div>
  );
}
