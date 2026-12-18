import type { Credential } from "../../types/models";
import { Input } from "../ui/Input";

interface ConnectionCredentialsRowProps {
  username: string;
  onUsernameChange: (v: string) => void;
  credentialId: string;
  onCredentialIdChange: (v: string) => void;
  credentials: Credential[];
  inlineSecret: string;
  onInlineSecretChange: (v: string) => void;
  hasExistingSecret: boolean;
  clearSecret: boolean;
  onClearSecretChange: (v: boolean) => void;
}

export function ConnectionCredentialsRow({
  username,
  onUsernameChange,
  credentialId,
  onCredentialIdChange,
  credentials,
  inlineSecret,
  onInlineSecretChange,
  hasExistingSecret,
  clearSecret,
  onClearSecretChange,
}: ConnectionCredentialsRowProps) {
  return (
    <>
      <div className="grid grid-cols-1 sm:grid-cols-3 gap-3">
        <Input
          label="Utilisateur"
          mono
          value={username}
          onChange={(e) => onUsernameChange(e.target.value)}
          placeholder="administrator"
        />
        <label className="flex flex-col gap-1 text-xs">
          <span className="font-medium text-[var(--text-secondary)]">Identifiant lié</span>
          <select
            value={credentialId}
            onChange={(e) => onCredentialIdChange(e.target.value)}
            className="h-8 px-2 rounded-md bg-[var(--bg-input)] border border-[var(--border-strong)] text-xs text-[var(--text-primary)]"
          >
            <option value="">Aucun (secret inline)</option>
            {credentials.map((c) => (
              <option key={c.id} value={c.id}>
                {c.name} ({c.username})
              </option>
            ))}
          </select>
        </label>
        <Input
          label={
            hasExistingSecret
              ? "Mot de passe inline (vide = inchangé)"
              : "Mot de passe inline"
          }
          type="password"
          value={inlineSecret}
          onChange={(e) => onInlineSecretChange(e.target.value)}
          placeholder={hasExistingSecret ? "••••••••" : ""}
        />
      </div>

      {hasExistingSecret && (
        <label className="flex items-center gap-2 text-xs text-rose-400 cursor-pointer">
          <input
            type="checkbox"
            checked={clearSecret}
            onChange={(e) => onClearSecretChange(e.target.checked)}
          />
          Supprimer le mot de passe inline existant
        </label>
      )}
    </>
  );
}
