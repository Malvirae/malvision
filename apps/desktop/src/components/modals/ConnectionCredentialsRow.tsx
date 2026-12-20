import type { Credential } from "../../types/models";
import { Input } from "../ui/Input";
import { ToggleSwitch } from "../ui/ToggleSwitch";

interface ConnectionCredentialsRowProps {
  username: string;
  onUsernameChange: (v: string) => void;
  hideUsername?: boolean;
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
  hideUsername = false,
  credentialId,
  onCredentialIdChange,
  credentials,
  inlineSecret,
  onInlineSecretChange,
  hasExistingSecret,
  clearSecret,
  onClearSecretChange,
}: ConnectionCredentialsRowProps) {
  const secretLabel = hideUsername
    ? hasExistingSecret
      ? "Mot de passe (vide = inchangé)"
      : "Mot de passe (accès non surveillé)"
    : hasExistingSecret
      ? "Mot de passe inline (vide = inchangé)"
      : "Mot de passe inline";

  return (
    <>
      <div
        className={`grid grid-cols-1 gap-3 ${hideUsername ? "sm:grid-cols-2" : "sm:grid-cols-3"}`}
      >
        {!hideUsername && (
          <Input
            label="Utilisateur"
            mono
            value={username}
            onChange={(e) => onUsernameChange(e.target.value)}
            placeholder="administrator"
          />
        )}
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
          label={secretLabel}
          type="password"
          value={inlineSecret}
          onChange={(e) => onInlineSecretChange(e.target.value)}
          placeholder={hasExistingSecret ? "••••••••" : ""}
        />
      </div>

      {hasExistingSecret && (
        <div className="flex items-center justify-between gap-3 py-1 px-2.5 rounded-lg border border-rose-400/20 bg-rose-500/8">
          <span className="text-xs text-rose-300">Supprimer le mot de passe inline existant</span>
          <ToggleSwitch
            checked={clearSecret}
            onChange={onClearSecretChange}
            ariaLabel="Supprimer le mot de passe inline existant"
          />
        </div>
      )}
    </>
  );
}
