/**
 * Key of the instruction text of a QTE. The penalty has a dedicated one when
 * the keeper does not read the aim, and a finger has its own wording for every
 * kind (`qte.touch.*`).
 */
export function qteTextKey(spec: { kind: string; untimed: boolean }, touch = false): string {
  const prefix = touch ? 'qte.touch.' : 'qte.';
  if (spec.kind === 'penalty' && spec.untimed) return `${prefix}penalty_untimed`;
  return `${prefix}${spec.kind}`;
}
