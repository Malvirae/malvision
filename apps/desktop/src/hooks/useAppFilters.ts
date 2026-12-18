import { useCallback, useState } from "react";
import { HOME_TAB_ID } from "./useWorkspaceTabs";
import { collectDescendantFolderIds, type TreeFilter } from "../lib/tree";
import type { WorkspaceSnapshot } from "../types/models";

interface UseAppFiltersArgs {
  workspace: WorkspaceSnapshot;
  focusTab: (pane: 0 | 1, tabId: string) => void;
}

export function useAppFilters({ workspace, focusTab }: UseAppFiltersArgs) {
  const [filter, setFilter] = useState<TreeFilter>({ query: "", scope: "all", protocol: "all" });
  const [expandedIds, setExpandedIds] = useState<Set<string>>(new Set());
  const [selectedConnectionId, setSelectedConnectionId] = useState<string | null>(null);
  const [selectedFolderId, setSelectedFolderId] = useState<string | null>(null);
  const [selectedTag, setSelectedTag] = useState<string | null>(null);

  const handleToggleExpand = useCallback((id: string) => {
    setExpandedIds((prev) => {
      const next = new Set(prev);
      if (next.has(id)) next.delete(id);
      else next.add(id);
      return next;
    });
  }, []);

  const handleSelectFolder = useCallback(
    (folderId: string | null) => {
      setSelectedFolderId((prev) => (folderId !== null && prev === folderId ? null : folderId));
      focusTab(0, HOME_TAB_ID);
    },
    [focusTab],
  );

  const handleSelectFolderFromPalette = useCallback(
    (folderId: string) => {
      setSelectedFolderId(folderId);
      setExpandedIds((prev) => new Set(prev).add(folderId));
      focusTab(0, HOME_TAB_ID);
    },
    [focusTab],
  );

  const handleSelectConnection = useCallback(
    (connId: string | null) => {
      setSelectedConnectionId(connId);
      if (connId !== null && selectedFolderId !== null) {
        const conn = workspace.connections.find((c) => c.connection.id === connId);
        const allowed = collectDescendantFolderIds(selectedFolderId, workspace.folders);
        if (!conn || !conn.connection.folder_id || !allowed.has(conn.connection.folder_id)) {
          setSelectedFolderId(null);
        }
      }
    },
    [selectedFolderId, workspace.connections, workspace.folders],
  );

  const handleToggleTag = useCallback(
    (tagName: string) => {
      setSelectedTag((prev) =>
        prev && prev.toLowerCase() === tagName.toLowerCase() ? null : tagName,
      );
      focusTab(0, HOME_TAB_ID);
    },
    [focusTab],
  );

  const handleFilterChange = useCallback(
    (next: TreeFilter) => {
      if (next.scope !== filter.scope) {
        setSelectedFolderId(null);
      }
      setFilter(next);
    },
    [filter.scope],
  );

  const handleSelectTab = useCallback(
    (pane: 0 | 1, tabId: string) => {
      if (tabId === HOME_TAB_ID) {
        setSelectedFolderId(null);
      }
      focusTab(pane, tabId);
    },
    [focusTab],
  );

  const resetDashboardFilters = useCallback(() => {
    setSelectedFolderId(null);
    setSelectedTag(null);
  }, []);

  return {
    filter,
    expandedIds,
    setExpandedIds,
    selectedConnectionId,
    setSelectedConnectionId,
    selectedFolderId,
    setSelectedFolderId,
    selectedTag,
    setSelectedTag,
    handleToggleExpand,
    handleSelectFolder,
    handleSelectFolderFromPalette,
    handleSelectConnection,
    handleToggleTag,
    handleFilterChange,
    handleSelectTab,
    resetDashboardFilters,
  };
}
