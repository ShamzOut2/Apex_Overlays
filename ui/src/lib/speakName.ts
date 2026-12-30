// Driver names as the race engineer says them. Names in a sim come typed every which way: in
// capitals (read out letter by letter: "D-U-N-L-O-P"), with numbers and team tags ("Smith2",
// "[ABC] Smith"), middle initials, and letters an English voice does not know how to say
// ("Łukasz", "Szymon", "van Dijk"). This tidies a name up and spells the hard parts the way
// they sound, before your own spellings (Race engineer → How to say names) are applied.

/** Lower-case words that belong to the surname ("van der Linde", "de la Rosa"). */
const PARTICLES = new Set(['ó', 'ní', 'nic', 'mac', 'van', 'von', 'der', 'den', 'de', 'del', 'della', 'di', 'da', 'dos', 'das', 'du', 'le', 'la', 'ten', 'ter', 'af', 'al', 'el', 'bin', 'ibn', 'st', 'st.']);
const SUFFIXES = new Set(['jr', 'jr.', 'sr', 'sr.', 'ii', 'iii', 'iv']);

type Rule = [RegExp, string];

/** Sound rules for a language, used only on words that look like that language (its letters or
 *  endings), so an English "William" never becomes "Villiam". Each word gets the first language
 *  whose tell-tale it shows; the rules run in order (longer letter groups first). */
const LANGUAGES: { name: string; tell: RegExp; rules: Rule[] }[] = [
  {
    name: 'polish',
    // "rz" only after a consonant or before "y" (Grzegorz, Przemysław, Jerzy), not German
    // Schwarz or Herzog; "sz" before a vowel (Szymon), not at a word's end.
    tell: /[łąęśćńźż]|szcz|[bcdgkpt]rz|rzy|cz[aeiouy]|sz[aeiouy]|ciech|(?:ski|cki|wicz|czyk|wski|ński|[aeiu]sz)$/i,
    rules: [
      [/szcz/gi, 'shch'],
      [/sz/gi, 'sh'],
      [/rz/gi, 'zh'],
      // The nasal vowels first, so the letters after them read as vowels.
      [/ą/g, 'on'],
      [/ę/g, 'en'],
      // A Polish "ch" (not one made from "cz"): "kh" where no vowel follows.
      [/ch(?=$|[^aeiouy])/gi, 'kh'],
      [/ci(?=[aeiouąę])/gi, 'ch'],
      [/cz/gi, 'ch'],
      // "w" sounds "v"; "ł" sounds "w" (in that order, so "ł" stays a "w").
      [/w/g, 'v'],
      [/W/g, 'V'],
      [/ł/g, 'w'],
      [/Ł/g, 'W'],
      [/ś/g, 'sh'],
      [/ć/g, 'ch'],
      [/ń/g, 'n'],
      [/[źż]/g, 'zh'],
      [/[ŹŻ]/g, 'Zh'],
      [/ó/g, 'oo'],
      [/j/g, 'y'],
      [/J/g, 'Y'],
      [/(?<=[^aeiou])y(?=[^aeiou]|$)/g, 'i'],
    ],
  },
  {
    name: 'czech',
    tell: /[šžčřěůý]/i,
    rules: [
      [/ř/g, 'rzh'],
      [/š/g, 'sh'],
      [/Š/g, 'Sh'],
      [/č/g, 'ch'],
      [/Č/g, 'Ch'],
      [/ž/g, 'zh'],
      [/Ž/g, 'Zh'],
      [/ě/g, 'ye'],
      [/ů/g, 'oo'],
      [/ý/g, 'ee'],
      [/á/g, 'aa'],
    ],
  },
  {
    name: 'nordic',
    // "aa" only as Nordic names have it (Kjærgaard, Haakon), not Aaron or Isaac.
    tell: /[æøå]|^kj|^sj|aa(?:rd|k|ge|s$)/i,
    rules: [
      [/^Kj/, 'Ky'],
      [/^Sj/, 'Sh'],
      [/æ/g, 'ai'],
      [/Æ/g, 'Ai'],
      [/^Aa/, 'Aw'],
      [/aa/g, 'aw'],
      [/å/g, 'aw'],
      [/Å/g, 'Aw'],
      [/ø/g, 'er'],
      [/Ø/g, 'Er'],
    ],
  },
  {
    name: 'dutch',
    // Not Joel or Noel: "oe" before the consonants Dutch names have it before (Koen, Hoek).
    tell: /ij|oe[kmnpstdfgvr]/i,
    rules: [
      [/^Th/, 'T'],
      [/ij/g, 'ay'],
      [/IJ/g, 'Ay'],
      [/oe/g, 'oo'],
    ],
  },
  {
    name: 'iberian',
    // "nh"/"lh" only in Portuguese endings (Coutinho, Carvalho), not Penhall.
    tell: /[ñãõç]|[nl]h[aeiou]s?$/i,
    rules: [
      [/ñ/g, 'ny'],
      [/ã/g, 'an'],
      [/õ/g, 'on'],
      [/ç/g, 's'],
      [/nh/g, 'ny'],
      [/lh/g, 'ly'],
    ],
  },
];

/** Letters no English voice knows, whatever the language. */
const ANYWHERE: Rule[] = [
  [/ß/g, 'ss'],
  [/ı/g, 'i'],
  [/ğ/g, ''],
  [/ş/g, 'sh'],
  [/þ/g, 'th'],
  [/ð/g, 'th'],
  [/đ/g, 'j'],
  [/ő/g, 'er'],
  [/ű/g, 'oo'],
];

/** One word spelled the way it sounds (see LANGUAGES). */
export function respell(word: string): string {
  let w = word;
  const lang = LANGUAGES.find((l) => l.tell.test(w));
  if (lang) for (const [re, to] of lang.rules) w = w.replace(re, to);
  for (const [re, to] of ANYWHERE) w = w.replace(re, to);
  // A capital at the start stays one ("Szymon" → "Shymon", not "shymon").
  if (w && word[0] !== word[0].toLowerCase()) w = w[0].toUpperCase() + w.slice(1);
  return w;
}

/** A word typed in capitals ("DUNLOP"), which a voice spells out: written as a name instead. */
const unshout = (w: string) => (w.length > 1 && w === w.toUpperCase() && /[A-ZÀ-Þ]/.test(w) ? w[0] + w.slice(1).toLowerCase() : w);

/** The name tidied: no team tags, numbers, nicknames in quotes or initials, capitals made a
 *  name, and the hard letters spelled as they sound. */
export function tidyName(raw: string): string[] {
  let n = raw
    .replace(/\[[^\]]*\]|\([^)]*\)|\{[^}]*\}|"[^"]*"|“[^”]*”/g, ' ')
    .replace(/[0-9_#*|]+/g, ' ')
    .replace(/\s+/g, ' ')
    .trim();
  const words = n.split(' ').filter(Boolean).map(unshout).map((w) => w.split('-').map(respell).join('-'));
  // Initials ("J.", "A") left out, unless they are all there is.
  const full = words.filter((w) => !/^[A-Za-z]\.?$/.test(w));
  return full.length ? full : words;
}

/** The surname: the last word with the particles before it and without "Jr." and the like. */
export function surname(words: string[]): string {
  const w = [...words];
  while (w.length > 1 && SUFFIXES.has(w[w.length - 1].toLowerCase())) w.pop();
  let i = w.length - 1;
  while (i > 1 && PARTICLES.has(w[i - 1].toLowerCase())) i--;
  return w.slice(i).join(' ');
}

/** A driver as said aloud: `style` "last", "full", "first" or "number". */
export function speakName(raw: string, number: string, style: string, spellings: [RegExp, string][]): string {
  if (style === 'number') return `car ${number}`;
  // Your spellings on the whole name first (a full name), then on its words.
  let whole = raw;
  for (const [re, to] of spellings) whole = whole.replace(re, to);
  const words = tidyName(whole);
  // Nothing but numbers or symbols: no number read out for a name.
  if (!words.length || !words.some((w) => /\p{L}/u.test(w))) return 'that car';
  const said = style === 'full' ? words.filter((x) => !SUFFIXES.has(x.toLowerCase())).join(' ') : style === 'first' ? words[0] : surname(words);
  let out = said;
  for (const [re, to] of spellings) out = out.replace(re, to);
  return out;
}

/** "Name = how it sounds" lines into spellings (whole words, any case). */
export function parseSpellings(text: string): [RegExp, string][] {
  return text
    .split('\n')
    .map((l) => l.split('='))
    .filter((p) => p.length === 2 && p[0].trim() && p[1].trim())
    .map(([a, b]) => [new RegExp(`(?<![\\p{L}])${a.trim().replace(/[.*+?^${}()|[\]\\]/g, '\\$&')}(?![\\p{L}])`, 'giu'), b.trim()]);
}
