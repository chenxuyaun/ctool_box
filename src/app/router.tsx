import { lazy, Suspense } from "react";
import { Routes, Route } from "react-router-dom";
import { AppLayout } from "./AppLayout";

// Lazy-loaded pages
const DashboardPage = lazy(() => import("@features/dashboard/DashboardPage"));
const FileToolsPage = lazy(() => import("@features/file-tools/FileToolsPage"));
const TranslatorPage = lazy(() => import("@features/translator/TranslatorPage"));
const SkillsPage = lazy(() => import("@features/skills/SkillsPage"));
const AgentsPage = lazy(() => import("@features/agents/AgentsPage"));
const WorkflowsPage = lazy(() => import("@features/workflows/WorkflowsPage"));
const PromptsPage = lazy(() => import("@features/prompts/PromptsPage"));
const ModelsPage = lazy(() => import("@features/models/ModelsPage"));
const PluginsPage = lazy(() => import("@features/plugins/PluginsPage"));
const SettingsPage = lazy(() => import("@features/settings/SettingsPage"));
const RunLogsPage = lazy(() => import("@features/run-logs/RunLogsPage"));

function PageFallback() {
  return (
    <div className="flex items-center justify-center h-48 text-gray-400 dark:text-gray-500">
      Loading...
    </div>
  );
}

export function AppRouter() {
  return (
    <Routes>
      <Route element={<AppLayout />}>
        <Route
          index
          element={
            <Suspense fallback={<PageFallback />}>
              <DashboardPage />
            </Suspense>
          }
        />
        <Route
          path="file-tools"
          element={
            <Suspense fallback={<PageFallback />}>
              <FileToolsPage />
            </Suspense>
          }
        />
        <Route
          path="translator"
          element={
            <Suspense fallback={<PageFallback />}>
              <TranslatorPage />
            </Suspense>
          }
        />
        <Route
          path="skills"
          element={
            <Suspense fallback={<PageFallback />}>
              <SkillsPage />
            </Suspense>
          }
        />
        <Route
          path="agents"
          element={
            <Suspense fallback={<PageFallback />}>
              <AgentsPage />
            </Suspense>
          }
        />
        <Route
          path="workflows"
          element={
            <Suspense fallback={<PageFallback />}>
              <WorkflowsPage />
            </Suspense>
          }
        />
        <Route
          path="prompts"
          element={
            <Suspense fallback={<PageFallback />}>
              <PromptsPage />
            </Suspense>
          }
        />
        <Route
          path="models"
          element={
            <Suspense fallback={<PageFallback />}>
              <ModelsPage />
            </Suspense>
          }
        />
        <Route
          path="plugins"
          element={
            <Suspense fallback={<PageFallback />}>
              <PluginsPage />
            </Suspense>
          }
        />
        <Route
          path="settings"
          element={
            <Suspense fallback={<PageFallback />}>
              <SettingsPage />
            </Suspense>
          }
        />
        <Route
          path="run-logs"
          element={
            <Suspense fallback={<PageFallback />}>
              <RunLogsPage />
            </Suspense>
          }
        />
      </Route>
    </Routes>
  );
}
