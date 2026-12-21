import { useEffect, useRef, useState } from "react";
import {
  buildConfigOnProtocolSwitch,
  isConnectionFormValid,
  resolveConnectionTarget,
  stripPortSuffix,
} from "../../lib/connectionForm";
import { createDefaultProtocolConfig } from "../../lib/protocols";
import { compareFolders } from "../../utils/sortNames";
import type {
  Credential,
  MergedConnection,
  MergedFolder,
  Protocol,
  ProtocolConfig,
  Tag,
  VaultSummary,
} from "../../types/models";
import type {
  CreateConnectionRequest,
  SecretPatch,
  UpdateConnectionRequest,
} from "../../types/requests";
import { Button } from "../ui/Button";
import { Input } from "../ui/Input";
import { Modal } from "../ui/Modal";
import { ConnectionCredentialsRow } from "./ConnectionCredentialsRow";
import { ConnectionExtrasSection } from "./ConnectionExtrasSection";
import { ConnectionHeaderFields } from "./ConnectionHeaderFields";
import { ProtocolFields } from "./ProtocolFields";

interface ConnectionModalProps {
  open: boolean;
  editing: MergedConnection | null;
  initialFolderId: string | null;
  initialVaultId: string | null;
  personalVaultId: string;
  vaults: VaultSummary[];
  folders: MergedFolder[];
  credentials: Credential[];
  tags: Tag[];
  onClose: () => void;
  onCreate: (req: CreateConnectionRequest) => Promise<void>;
  onUpdate: (req: UpdateConnectionRequest) => Promise<void>;
  onMoveToVault: (id: string, targetVaultId: string, folderId: string | null) => Promise<void>;
  onQuickCreateTag: (vaultId: string, name: string) => Promise<string | null>;
  onError?: (message: string) => void;
}

export function ConnectionModal({
  open,
  editing,
  initialFolderId,
  initialVaultId,
  personalVaultId,
  vaults,
  folders,
  credentials,
  tags,
  onClose,
  onCreate,
  onUpdate,
  onMoveToVault,
  onQuickCreateTag,
  onError,
}: ConnectionModalProps) {
  const writableVaults = vaults.filter((v) => v.status === "unlocked" && !v.is_read_only);
  const sharedVault = writableVaults.find((v) => v.kind === "shared");
  const wasOpenRef = useRef(false);
  const lastEditIdRef = useRef<string | null>(null);
  const [targetVaultId, setTargetVaultId] = useState(personalVaultId);
  const [folderId, setFolderId] = useState<string | null>(null);
  const [name, setName] = useState("");
  const [protocol, setProtocol] = useState<Protocol>("rdp");
  const [host, setHost] = useState("");
  const [portText, setPortText] = useState("3389");
  const [username, setUsername] = useState("");
  const [credentialId, setCredentialId] = useState("");
  const [inlineSecret, setInlineSecret] = useState("");
  const [clearSecret, setClearSecret] = useState(false);
  const [protocolConfig, setProtocolConfig] = useState<ProtocolConfig>(() =>
    createDefaultProtocolConfig("rdp"),
  );
  const [wolOpen, setWolOpen] = useState(false);
  const [wolHost, setWolHost] = useState("");
  const [wolMac, setWolMac] = useState("");
  const [wolPort, setWolPort] = useState("9");
  const [selectedTags, setSelectedTags] = useState<string[]>([]);
  const [newTagName, setNewTagName] = useState("");
  const [notes, setNotes] = useState("");
  const [isPriority, setIsPriority] = useState(false);
  const [busy, setBusy] = useState(false);
  const [errorMsg, setErrorMsg] = useState<string | null>(null);

  useEffect(() => {
    if (!open) {
      wasOpenRef.current = false;
      lastEditIdRef.current = null;
      setErrorMsg(null);
      return;
    }
    const editId = editing?.connection.id ?? null;
    if (wasOpenRef.current && lastEditIdRef.current === editId) return;
    wasOpenRef.current = true;
    lastEditIdRef.current = editId;
    setErrorMsg(null);

    if (editing) {
      const c = editing.connection;
      const isExt = c.protocol === "anydesk" || c.protocol === "rustdesk";
      setTargetVaultId(editing.source_vault_id);
      setFolderId(c.folder_id);
      setName(c.name);
      setProtocol(c.protocol);
      setHost(c.host);
      setPortText(isExt ? "" : c.port ? String(c.port) : "");
      setUsername(isExt ? "" : c.username ?? "");
      setCredentialId(c.credential_id ?? "");
      setInlineSecret("");
      setClearSecret(false);
      if (c.protocol === "web" && c.protocol_config.type === "web" && !c.protocol_config.url.trim() && c.host) {
        const suffix = c.port && c.port !== 443 ? `:${c.port}` : "";
        setProtocolConfig({ ...c.protocol_config, url: `https://${c.host}${suffix}` });
      } else if (isExt && c.protocol_config.type === "external_app") {
        setProtocolConfig({
          ...c.protocol_config,
          remote_id: stripPortSuffix(c.protocol_config.remote_id.trim() || c.host),
        });
      } else {
        setProtocolConfig(c.protocol_config);
      }
      setWolOpen(Boolean(c.wol));
      setWolHost(c.wol?.host ?? "");
      setWolMac(c.wol?.mac ?? "");
      setWolPort(String(c.wol?.port ?? 9));
      setSelectedTags(c.tags);
      setNotes(c.notes_markdown);
      setIsPriority(c.is_priority);
    } else {
      setTargetVaultId(initialVaultId ?? (sharedVault ? sharedVault.id : personalVaultId));
      setFolderId(initialFolderId);
      setName("");
      setProtocol("rdp");
      setHost("");
      setPortText("3389");
      setUsername("");
      setCredentialId("");
      setInlineSecret("");
      setClearSecret(false);
      setProtocolConfig(createDefaultProtocolConfig("rdp"));
      setWolOpen(false);
      setWolHost("");
      setWolMac("");
      setWolPort("9");
      setSelectedTags([]);
      setNotes("");
      setIsPriority(false);
    }
  }, [open, editing, initialFolderId, initialVaultId, personalVaultId, sharedVault]);

  const handleSelectProtocol = (next: Protocol) => {
    const switched = buildConfigOnProtocolSwitch(next, host, protocolConfig);
    setProtocol(next);
    setPortText(switched.portText);
    setProtocolConfig(switched.protocolConfig);
    setHost(switched.nextHost);
    setErrorMsg(null);
  };

  const targetVault = vaults.find((v) => v.id === targetVaultId);
  const isPersonalTarget = targetVaultId === personalVaultId || targetVault?.kind === "personal";
  const isExternalApp = protocol === "anydesk" || protocol === "rustdesk";
  const hideHostAndPort = protocol === "web" || isExternalApp;
  const canSubmit = isConnectionFormValid(protocol, name, host, protocolConfig);

  const handleSubmit = async () => {
    setBusy(true);
    setErrorMsg(null);
    try {
      const target = resolveConnectionTarget(protocol, host, portText, username, protocolConfig);
      if (!target.ok) {
        setErrorMsg(target.error);
        onError?.(target.error);
        return;
      }
      const { host: resolvedHost, port: resolvedPort, username: resolvedUser, protocolConfig: resolvedConfig } =
        target.data;
      const wol =
        wolHost.trim() && wolMac.trim()
          ? { host: wolHost.trim(), mac: wolMac.trim(), port: Number(wolPort) || 9 }
          : null;

      if (editing) {
        if (targetVaultId !== editing.source_vault_id) {
          await onMoveToVault(editing.connection.id, targetVaultId, folderId);
        }
        const secret_patch: SecretPatch = clearSecret
          ? { mode: "clear" }
          : inlineSecret
            ? { mode: "set", value: inlineSecret }
            : { mode: "keep" };
        await onUpdate({
          id: editing.connection.id,
          folder_id: folderId,
          credential_id: credentialId || null,
          name: name.trim(),
          protocol,
          host: resolvedHost,
          port: resolvedPort,
          username: resolvedUser,
          secret_patch,
          protocol_config: resolvedConfig,
          wol,
          tags: selectedTags,
          icon: null,
          color: null,
          notes_markdown: notes,
          is_priority: isPriority,
        });
      } else {
        await onCreate({
          vault_id: targetVaultId,
          folder_id: folderId,
          credential_id: credentialId || null,
          name: name.trim(),
          protocol,
          host: resolvedHost,
          port: resolvedPort,
          username: resolvedUser,
          inline_secret: inlineSecret || null,
          protocol_config: resolvedConfig,
          wol,
          tags: selectedTags,
          icon: null,
          color: null,
          notes_markdown: notes,
          is_priority: isPriority,
        });
      }
      onClose();
    } catch (err) {
      const msg = String(err);
      setErrorMsg(msg);
      onError?.(msg);
    } finally {
      setBusy(false);
    }
  };

  const availableTags = tags.filter((t) => t.vault_id === targetVaultId);
  const sortedFolders = folders.slice().sort(compareFolders);

  return (
    <Modal
      open={open}
      onClose={onClose}
      title={editing ? `Modifier « ${editing.connection.name} »` : "Nouvelle connexion"}
      maxWidthClass="max-w-2xl"
      footer={
        <>
          <Button variant="ghost" onClick={onClose}>
            Annuler
          </Button>
          <Button
            variant="primary"
            disabled={busy || !canSubmit}
            onClick={() => void handleSubmit()}
          >
            {editing ? "Enregistrer" : "Créer la connexion"}
          </Button>
        </>
      }
    >
      <div className="flex flex-col gap-4">
        {errorMsg && (
          <div className="rounded-lg border border-rose-500/40 bg-rose-500/12 px-3 py-2 text-xs text-rose-300">
            {errorMsg}
          </div>
        )}
        <ConnectionHeaderFields
          writableVaults={writableVaults}
          targetVaultId={targetVaultId}
          isPersonalTarget={isPersonalTarget}
          protocol={protocol}
          onTargetVaultChange={setTargetVaultId}
          onSelectProtocol={handleSelectProtocol}
        />

        <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
          <Input
            label="Nom affiché"
            value={name}
            onChange={(e) => setName(e.target.value)}
            placeholder="SRV-AD-01"
          />
          <label className="flex flex-col gap-1 text-xs">
            <span className="font-medium text-[var(--text-secondary)]">Dossier</span>
            <select
              value={folderId ?? ""}
              onChange={(e) => setFolderId(e.target.value || null)}
              className="h-8 px-2.5 rounded-md bg-[var(--bg-input)] border border-[var(--border-strong)] text-xs text-[var(--text-primary)]"
            >
              <option value="">Racine</option>
              {sortedFolders.map((f) => (
                <option key={f.folder.id} value={f.folder.id}>
                  {f.folder.name} ({f.vault_name || (f.source_vault_kind === "shared" ? "Partagé" : "Perso")})
                </option>
              ))}
            </select>
          </label>
        </div>

        {!hideHostAndPort && (
          <div className="grid grid-cols-3 gap-3">
            <div className="col-span-2">
              <Input
                label="Hôte / IP"
                mono
                value={host}
                onChange={(e) => setHost(e.target.value)}
                placeholder="10.10.1.25"
              />
            </div>
            <Input
              label="Port"
              type="number"
              mono
              value={portText}
              onChange={(e) => setPortText(e.target.value)}
              placeholder="Auto"
            />
          </div>
        )}

        <ProtocolFields
          protocol={protocol}
          config={protocolConfig}
          sshKeyCredentials={credentials.filter((c) => c.kind === "ssh_key")}
          onChange={setProtocolConfig}
        />

        <ConnectionCredentialsRow
          username={username}
          onUsernameChange={setUsername}
          hideUsername={isExternalApp}
          credentialId={credentialId}
          onCredentialIdChange={setCredentialId}
          credentials={credentials}
          inlineSecret={inlineSecret}
          onInlineSecretChange={(v) => {
            setInlineSecret(v);
            setClearSecret(false);
          }}
          hasExistingSecret={Boolean(editing?.has_inline_secret)}
          clearSecret={clearSecret}
          onClearSecretChange={setClearSecret}
        />

        <ConnectionExtrasSection
          availableTags={availableTags}
          selectedTags={selectedTags}
          onToggleTag={(id) =>
            setSelectedTags((prev) =>
              prev.includes(id) ? prev.filter((x) => x !== id) : [...prev, id],
            )
          }
          newTagName={newTagName}
          onNewTagNameChange={setNewTagName}
          onCreateTag={() => {
            const val = newTagName.trim();
            if (!val) return;
            setNewTagName("");
            void onQuickCreateTag(targetVaultId, val).then((createdId) => {
              if (createdId) {
                setSelectedTags((prev) =>
                  prev.includes(createdId) ? prev : [...prev, createdId],
                );
              }
            });
          }}
          wolOpen={wolOpen}
          onToggleWol={() => setWolOpen((v) => !v)}
          wolHost={wolHost}
          onWolHostChange={setWolHost}
          wolMac={wolMac}
          onWolMacChange={setWolMac}
          wolPort={wolPort}
          onWolPortChange={setWolPort}
          isPriority={isPriority}
          onPriorityChange={setIsPriority}
          notes={notes}
          onNotesChange={setNotes}
        />
      </div>
    </Modal>
  );
}
