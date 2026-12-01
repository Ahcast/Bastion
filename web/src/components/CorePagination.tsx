import type { PageResult } from '../types.js';
import { DocumentPagination } from './DocumentWorkspace.js';

// Core lists predate has_more; a full page keeps Next available, including a
// possible final empty page from which Previous remains available.
export default function CorePagination({ data, page, change }: { data: PageResult<unknown> | null; page: number; change: (page: number) => void }) {
  return <DocumentPagination page={page} change={change} busy={!data} hasMore={Boolean(data && (data.has_more ?? data.items.length >= data.page_size))} />;
}
