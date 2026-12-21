import test from "node:test";
import assert from "node:assert/strict";
import { buildWorkspaceTree, connectionMatchesFilter } from "../src/lib/tree.ts";

function makeFolder(id, name, vaultId = "v-shared", opts = {}) {
  return {
    folder: {
      id,
      vault_id: vaultId,
      parent_id: opts.parentId ?? null,
      name,
      icon: null,
      color: null,
      sort_order: opts.sortOrder ?? 0,
      notes_markdown: "",
      created_at: "2026-01-01T00:00:00Z",
      updated_at: "2026-01-01T00:00:00Z",
    },
    source_vault_id: vaultId,
    source_vault_kind: vaultId === "v-perso" ? "personal" : "shared",
    vault_name: vaultId === "v-perso" ? "Malvi" : "Aloa Commun",
    is_personal_in_shared: false,
    is_orphaned_parent: false,
    is_favorite: opts.isFavorite ?? false,
    is_pinned: opts.isPinned ?? false,
    personal_notes_markdown: null,
    custom_color: null,
  };
}

function makeConn(id, name, folderId = null, vaultId = "v-shared", opts = {}) {
  return {
    connection: {
      id,
      vault_id: vaultId,
      folder_id: folderId,
      credential_id: null,
      name,
      protocol: "rdp",
      host: "10.0.0.1",
      port: 3389,
      username: null,
      has_inline_secret: false,
      protocol_config: { type: "rdp" },
      wol: null,
      tags: [],
      icon: null,
      color: null,
      is_priority: opts.isPriority ?? false,
      notes_markdown: "",
      last_connected_at: null,
      created_at: "2026-01-01T00:00:00Z",
      updated_at: "2026-01-01T00:00:00Z",
    },
    source_vault_id: vaultId,
    source_vault_kind: vaultId === "v-perso" ? "personal" : "shared",
    vault_name: vaultId === "v-perso" ? "Malvi" : "Aloa Commun",
    is_personal_in_shared: false,
    is_orphaned_parent: false,
    is_favorite: opts.isFavorite ?? false,
    is_pinned: opts.isPinned ?? false,
    override_credential_id: null,
    personal_notes_markdown: null,
    custom_color: null,
    credential_name: null,
    tag_names: [],
  };
}

test("hoists root priority connections above root folders and keeps normal root connections below", () => {
  const folders = [
    makeFolder("f-ftp", "FTP"),
    makeFolder("f-infra", "_Infra"),
  ];
  const connections = [
    makeConn("c-norm-z", "Zebra Root", null, "v-perso", { isPriority: false }),
    makeConn("c-prio-b", "Bravo Priority", null, "v-perso", { isPriority: true }),
    makeConn("c-prio-a", "Alpha Priority", null, "v-perso", { isPriority: true }),
    makeConn("c-norm-a", "Alpha Root", null, "v-perso", { isPriority: false }),
    makeConn("c-fold-norm", "Z-Normal", "f-ftp", "v-shared", { isPriority: false }),
    makeConn("c-fold-prio", "Z-Priority", "f-ftp", "v-shared", { isPriority: true }),
    makeConn("c-fold-norm2", "A-Normal", "f-ftp", "v-shared", { isPriority: false }),
  ];

  const tree = buildWorkspaceTree(folders, connections, {
    query: "",
    scope: "all",
    protocol: "all",
  });

  assert.deepEqual(
    tree.rootPriorityConnections.map((c) => c.connection.name),
    ["Alpha Priority", "Bravo Priority"],
  );
  assert.deepEqual(
    tree.roots.map((n) => n.folder.folder.name),
    ["_Infra", "FTP"],
  );
  assert.deepEqual(
    tree.rootConnections.map((c) => c.connection.name),
    ["Alpha Root", "Zebra Root"],
  );

  const ftpNode = tree.roots.find((n) => n.folder.folder.id === "f-ftp");
  assert.ok(ftpNode);
  assert.deepEqual(
    ftpNode.connections.map((c) => c.connection.name),
    ["Z-Priority", "A-Normal", "Z-Normal"],
  );
});

test("ignores legacy is_pinned for favorites filter and supports vault:<id> scope", () => {
  const pinnedOnly = makeConn("c1", "Pinned Only", null, "v-perso", {
    isPinned: true,
    isFavorite: false,
  });
  const favShared = makeConn("c2", "Fav Shared", null, "v-shared", {
    isPinned: false,
    isFavorite: true,
  });

  const favFilter = { query: "", scope: "favorites", protocol: "all" };
  assert.equal(connectionMatchesFilter(pinnedOnly, favFilter), false);
  assert.equal(connectionMatchesFilter(favShared, favFilter), true);

  const vaultFilter = { query: "", scope: "vault:v-perso", protocol: "all" };
  assert.equal(connectionMatchesFilter(pinnedOnly, vaultFilter), true);
  assert.equal(connectionMatchesFilter(favShared, vaultFilter), false);
});
