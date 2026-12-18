import { useState } from "react";
import { ArrowLeft, ArrowRight, PlusCircle, ShieldCheck, User, Users } from "lucide-react";
import malvisionLogo from "../../assets/malvision-logo.png";
import { api } from "../../lib/api";
import {
  CreateTeamStepForm,
  JoinTeamStepForm,
  SoloStepForm,
  type CreateTeamFormState,
  type JoinTeamFormState,
  type SoloFormState,
} from "./OnboardingStepForms";

type OnboardingScenario = "solo" | "join_team" | "create_team";

interface OnboardingWizardProps {
  onCompleted: () => Promise<void>;
  onError: (msg: string) => void;
  onSuccess: (msg: string, detail?: string) => void;
}

const SCENARIOS: {
  id: OnboardingScenario;
  title: string;
  description: string;
  recommended?: boolean;
  icon: React.ReactNode;
}[] = [
  {
    id: "solo",
    title: "Démarrer en solo",
    description: "Crée automatiquement votre espace personnel chiffré sur cet ordinateur.",
    recommended: true,
    icon: <User className="w-5 h-5 text-indigo-400" />,
  },
  {
    id: "join_team",
    title: "Rejoindre un coffre d'équipe",
    description:
      "Connectez-vous à un coffre partagé déjà créé par votre équipe (serveur, NAS, cloud).",
    icon: <Users className="w-5 h-5 text-sky-400" />,
  },
  {
    id: "create_team",
    title: "Créer un coffre d'équipe",
    description: "Initialisez un nouveau coffre partagé dans un dossier réseau ou cloud.",
    icon: <PlusCircle className="w-5 h-5 text-emerald-400" />,
  },
];

function validateRequiredPassword(pw: string, confirm: string, label: string): string | null {
  if (pw.length < 8) return `${label} : minimum 8 caractères requis.`;
  if (pw !== confirm) return `${label} : les mots de passe ne correspondent pas.`;
  return null;
}

export function OnboardingWizard({ onCompleted, onError, onSuccess }: OnboardingWizardProps) {
  const [scenario, setScenario] = useState<OnboardingScenario | null>(null);
  const [busy, setBusy] = useState(false);

  const [solo, setSolo] = useState<SoloFormState>({
    name: "Personnel",
    password: "",
    confirmPassword: "",
    rememberPc: true,
  });

  const [joinTeam, setJoinTeam] = useState<JoinTeamFormState>({
    path: "",
    password: "",
    rememberPc: true,
    readOnly: false,
    alsoCreatePersonal: false,
    personalPassword: "",
    personalConfirm: "",
  });

  const [createTeam, setCreateTeam] = useState<CreateTeamFormState>({
    name: "",
    path: "",
    password: "",
    confirmPassword: "",
    rememberPc: true,
    adminPassword: "",
    adminConfirm: "",
  });

  const handleSubmitSolo = async () => {
    const pwErr = validateRequiredPassword(solo.password, solo.confirmPassword, "Mot de passe maître");
    if (pwErr) {
      onError(pwErr);
      return;
    }
    setBusy(true);
    try {
      await api.createVault({
        path: null,
        name: solo.name.trim() || "Personnel",
        kind: "personal",
        password: solo.password,
        remember_on_this_pc: solo.rememberPc,
        color: null,
      });
      await api.setOnboardingCompleted(true);
      onSuccess("Espace personnel créé", solo.name.trim() || "Personnel");
      await onCompleted();
    } catch (err) {
      onError(String(err));
    } finally {
      setBusy(false);
    }
  };

  const handleSubmitJoinTeam = async () => {
    if (!joinTeam.path.trim()) {
      onError("Veuillez sélectionner le fichier du coffre partagé.");
      return;
    }
    if (joinTeam.alsoCreatePersonal) {
      const pErr = validateRequiredPassword(
        joinTeam.personalPassword,
        joinTeam.personalConfirm,
        "Espace personnel",
      );
      if (pErr) {
        onError(pErr);
        return;
      }
    }
    setBusy(true);
    try {
      const summaries = await api.openExistingVault({
        path: joinTeam.path.trim(),
        read_only: joinTeam.readOnly,
        remember_on_this_pc: joinTeam.rememberPc,
        color: null,
        password: joinTeam.password || null,
      });

      const sharedStillLocked = summaries.every((v) => v.status === "locked");
      if (sharedStillLocked && !joinTeam.alsoCreatePersonal) {
        onError("Ce coffre est protégé par un mot de passe. Veuillez le saisir ci-dessus.");
        return;
      }

      if (joinTeam.alsoCreatePersonal && !summaries.some((v) => v.kind === "personal")) {
        await api.createVault({
          path: null,
          name: "Personnel",
          kind: "personal",
          password: joinTeam.personalPassword,
          remember_on_this_pc: joinTeam.rememberPc,
          color: null,
        });
      }

      await api.setOnboardingCompleted(true);
      onSuccess("Coffre d'équipe ouvert", joinTeam.path.trim());
      await onCompleted();
    } catch (err) {
      onError(String(err));
    } finally {
      setBusy(false);
    }
  };

  const handleSubmitCreateTeam = async () => {
    if (!createTeam.name.trim() || !createTeam.path.trim()) {
      onError("Veuillez renseigner un nom et un emplacement partagé.");
      return;
    }
    const pwErr = validateRequiredPassword(
      createTeam.password,
      createTeam.confirmPassword,
      "Mot de passe maître",
    );
    if (pwErr) {
      onError(pwErr);
      return;
    }
    if (createTeam.adminPassword.trim().length > 0) {
      const adminErr = validateRequiredPassword(
        createTeam.adminPassword,
        createTeam.adminConfirm,
        "Mot de passe Administrateur",
      );
      if (adminErr) {
        onError(adminErr);
        return;
      }
    }
    setBusy(true);
    try {
      await api.createVault({
        path: createTeam.path.trim(),
        name: createTeam.name.trim(),
        kind: "shared",
        password: createTeam.password,
        admin_password: createTeam.adminPassword.trim() ? createTeam.adminPassword : null,
        remember_on_this_pc: createTeam.rememberPc,
        color: null,
      });
      await api.setOnboardingCompleted(true);
      onSuccess("Coffre d'équipe créé", createTeam.name.trim());
      await onCompleted();
    } catch (err) {
      onError(String(err));
    } finally {
      setBusy(false);
    }
  };

  const activeScenario = SCENARIOS.find((s) => s.id === scenario) ?? null;

  return (
    <div className="relative flex-1 h-full overflow-y-auto px-6 py-8 flex flex-col items-center justify-center">
      <div className="w-full max-w-2xl my-auto flex flex-col gap-6">
        <div className="flex flex-col items-center text-center gap-3">
          <div className="lg-card h-14 w-14 rounded-2xl flex items-center justify-center">
            <img src={malvisionLogo} alt="Malvision" className="relative z-10 w-8 h-8 object-contain" />
          </div>
          <div>
            <h1 className="text-2xl font-semibold tracking-tight text-[var(--text-primary)]">
              {activeScenario ? activeScenario.title : "Comment souhaitez-vous démarrer ?"}
            </h1>
            <p className="text-xs text-[var(--text-secondary)] mt-1 max-w-md mx-auto">
              {activeScenario
                ? activeScenario.description
                : "Configurez votre premier espace chiffré en quelques secondes."}
            </p>
          </div>
        </div>

        {!scenario ? (
          <div className="flex flex-col gap-3">
            {SCENARIOS.map((item) => (
              <button
                key={item.id}
                type="button"
                onClick={() => setScenario(item.id)}
                className="motion-fast lg-card group rounded-[20px] p-5 flex items-center gap-4 text-left hover:-translate-y-[1px] active:scale-[0.99] cursor-pointer"
              >
                <div className="relative z-10 h-11 w-11 rounded-2xl bg-[var(--bg-input)] border border-[var(--border-subtle)] flex items-center justify-center shrink-0">
                  {item.icon}
                </div>
                <div className="relative z-10 flex-1 min-w-0">
                  <div className="flex items-center gap-2 flex-wrap">
                    <span className="text-sm font-semibold text-[var(--text-primary)]">
                      {item.title}
                    </span>
                    {item.recommended && (
                      <span className="inline-flex items-center gap-1 px-2 py-0.5 rounded-full text-[10px] font-medium bg-indigo-500/15 border border-indigo-400/35 text-indigo-300">
                        <ShieldCheck className="w-2.5 h-2.5" />
                        Recommandé
                      </span>
                    )}
                  </div>
                  <p className="text-xs text-[var(--text-secondary)] mt-1">{item.description}</p>
                </div>
                <ArrowRight className="relative z-10 w-4 h-4 text-[var(--text-muted)] group-hover:text-[var(--text-primary)] group-hover:translate-x-0.5 transition-transform shrink-0" />
              </button>
            ))}
          </div>
        ) : (
          <div className="lg-card rounded-[24px] p-6 flex flex-col gap-4">
            <button
              type="button"
              onClick={() => setScenario(null)}
              disabled={busy}
              className="relative z-10 self-start inline-flex items-center gap-1.5 text-xs text-[var(--text-secondary)] hover:text-[var(--text-primary)] cursor-pointer"
            >
              <ArrowLeft className="w-3.5 h-3.5" />
              Retour
            </button>

            <div className="relative z-10">
              {scenario === "solo" && (
                <SoloStepForm
                  state={solo}
                  onChange={setSolo}
                  busy={busy}
                  onSubmit={() => void handleSubmitSolo()}
                />
              )}
              {scenario === "join_team" && (
                <JoinTeamStepForm
                  state={joinTeam}
                  onChange={setJoinTeam}
                  busy={busy}
                  onSubmit={() => void handleSubmitJoinTeam()}
                />
              )}
              {scenario === "create_team" && (
                <CreateTeamStepForm
                  state={createTeam}
                  onChange={setCreateTeam}
                  busy={busy}
                  onSubmit={() => void handleSubmitCreateTeam()}
                />
              )}
            </div>
          </div>
        )}

        <p className="text-center text-[11px] text-[var(--text-muted)]">
          Vous venez de Malvision v1 ? Vous pourrez importer vos connexions depuis{" "}
          <span className="text-[var(--text-secondary)] font-medium">
            Réglages → Import / Export
          </span>{" "}
          juste après.
        </p>
      </div>
    </div>
  );
}
