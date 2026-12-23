let n = 0;
export function uid(awalan: string): string {
  n += 1;
  return `fr-${awalan}-${n}`;
}
