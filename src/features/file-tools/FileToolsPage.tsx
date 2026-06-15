export default function FileToolsPage() {
  return (
    <div>
      <h1 className="text-2xl font-bold text-gray-900 dark:text-white mb-2">File Tools</h1>
      <p className="text-sm text-gray-500 dark:text-gray-400 mb-6">
        Read, convert, and process PDF, Word, Excel, PPT, Markdown, TXT, images and more.
      </p>
      <div className="rounded-lg border border-dashed border-gray-300 dark:border-gray-600 p-12 text-center">
        <span className="text-4xl">📄</span>
        <p className="mt-3 text-sm text-gray-500 dark:text-gray-400">
          File processing will be available in a future update.
        </p>
        <p className="mt-1 text-xs text-gray-400 dark:text-gray-500">
          Planned: drag & drop, batch processing, OCR, audio transcription
        </p>
      </div>
    </div>
  );
}
