/**
 * Typed contracts shared between the React frontend and the Rust backend.
 * These mirror the IPC request/response DTOs.
 */

export const APP_NAME = "Desktop Canvas";

export interface AppInfo {
  name: string;
  version: string;
}
