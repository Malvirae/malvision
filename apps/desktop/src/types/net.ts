export type ProbeState = "online" | "offline" | "checking" | "not_applicable";

export interface HostProbeResult {
  connection_id: string;
  state: ProbeState;
  latency_ms: number | null;
  checked_at: string;
  detail: string | null;
}

export interface DnsResult {
  host: string;
  addresses: string[];
  latency_ms: number;
}

export interface PortCheckResult {
  port: number;
  label: string;
  open: boolean;
  latency_ms: number | null;
}

export interface PingReply {
  seq: number;
  success: boolean;
  addr: string | null;
  rtt_ms: number | null;
  ttl: number | null;
  error: string | null;
}

export interface TracerouteHop {
  hop: number;
  addr: string | null;
  rtt_ms: number | null;
  reached_target: boolean;
  timed_out: boolean;
}

export interface WolWaitTick {
  attempt: number;
  elapsed_secs: number;
  max_wait_secs: number;
  online: boolean;
  latency_ms: number | null;
  detail: string | null;
}

export interface WolOnlineEvent {
  connection_id: string;
  name: string;
  host: string;
  port: number;
  latency_ms: number | null;
}

export interface WolWatchState {
  waiting: boolean;
  elapsedSecs: number;
  attempt: number;
  detail: string | null;
}

export interface DiagDonePayload {
  cancelled: boolean;
  error: string | null;
}

export interface NetworkDiagTarget {
  host: string;
  port: number;
  name?: string;
}
