"""Pure-Python AES-CBC decoder for Everybody Codes puzzle inputs.

Usage:
    python decode.py KEY ENCRYPTED [OUTPUT]

KEY is the per-part AES key from
https://api.everybody.codes/event/{YYYY}/quest/{D} (the key1/key2/key3 value).
ENCRYPTED is either a hex string, a path to a file containing the hex string,
or '-' (or omitted) to read the hex string from standard input.
OUTPUT is an optional output file path; when omitted the decrypted text is
written to standard output.

The key is UTF-8 encoded and the IV is the first 16 bytes of the key, matching
the Everybody Codes web client and the Java reference decoder. This script uses
only the Python standard library.
"""

from __future__ import annotations

import sys
from pathlib import Path


def _gmul(a: int, b: int) -> int:
    """Multiply two bytes in GF(2^8) with the AES reduction polynomial."""
    product = 0
    for _ in range(8):
        if b & 1:
            product ^= a
        high_bit = a & 0x80
        a = (a << 1) & 0xFF
        if high_bit:
            a ^= 0x1B
        b >>= 1
    return product


def _xtime(a: int) -> int:
    return ((a << 1) & 0xFF) ^ (0x1B if a & 0x80 else 0)


def _rotl8(value: int, shift: int) -> int:
    return ((value << shift) | (value >> (8 - shift))) & 0xFF


def _gf_inverse(value: int) -> int:
    """Return value^254 in GF(2^8), i.e. the multiplicative inverse."""
    if value == 0:
        return 0
    result = 1
    base = value
    exponent = 254
    while exponent:
        if exponent & 1:
            result = _gmul(result, base)
        base = _gmul(base, base)
        exponent >>= 1
    return result


def _make_sboxes() -> tuple[list[int], list[int]]:
    sbox = []
    for value in range(256):
        inv = _gf_inverse(value)
        sbox.append(
            inv
            ^ _rotl8(inv, 1)
            ^ _rotl8(inv, 2)
            ^ _rotl8(inv, 3)
            ^ _rotl8(inv, 4)
            ^ 0x63
        )
    inv_sbox = [0] * 256
    for value, mapped in enumerate(sbox):
        inv_sbox[mapped] = value
    return sbox, inv_sbox


_SBOX, _INV_SBOX = _make_sboxes()


def _expand_key(key: bytes) -> tuple[list[bytes], int]:
    if len(key) not in (16, 24, 32):
        raise ValueError(f"AES key must be 16, 24, or 32 bytes, got {len(key)}")
    nk = len(key) // 4
    nr = nk + 6
    words = [list(key[i : i + 4]) for i in range(0, len(key), 4)]
    rcon = 1
    for index in range(nk, 4 * (nr + 1)):
        temp = words[index - 1][:]
        if index % nk == 0:
            temp = [_SBOX[b] for b in temp[1:] + temp[:1]]
            temp[0] ^= rcon
            rcon = _xtime(rcon)
        elif nk > 6 and index % nk == 4:
            temp = [_SBOX[b] for b in temp]
        words.append(
            [words[index - nk][j] ^ temp[j] for j in range(4)]
        )
    round_keys = [
        bytes(b for word in words[4 * rnd : 4 * rnd + 4] for b in word)
        for rnd in range(nr + 1)
    ]
    return round_keys, nr


def _add_round_key(state: list[int], round_key: bytes) -> None:
    for index in range(16):
        state[index] ^= round_key[index]


def _inv_shift_rows(state: list[int]) -> list[int]:
    shifted = [0] * 16
    for col in range(4):
        for row in range(4):
            shifted[4 * col + row] = state[4 * ((col - row) % 4) + row]
    return shifted


def _inv_mix_columns(state: list[int]) -> list[int]:
    mixed = [0] * 16
    for col in range(4):
        base = 4 * col
        a0, a1, a2, a3 = state[base : base + 4]
        mixed[base] = (
            _gmul(14, a0) ^ _gmul(11, a1) ^ _gmul(13, a2) ^ _gmul(9, a3)
        )
        mixed[base + 1] = (
            _gmul(9, a0) ^ _gmul(14, a1) ^ _gmul(11, a2) ^ _gmul(13, a3)
        )
        mixed[base + 2] = (
            _gmul(13, a0) ^ _gmul(9, a1) ^ _gmul(14, a2) ^ _gmul(11, a3)
        )
        mixed[base + 3] = (
            _gmul(11, a0) ^ _gmul(13, a1) ^ _gmul(9, a2) ^ _gmul(14, a3)
        )
    return mixed


def _decrypt_block(block: bytes, round_keys: list[bytes], nr: int) -> bytes:
    state = list(block)
    _add_round_key(state, round_keys[nr])
    for rnd in range(nr - 1, 0, -1):
        state = _inv_shift_rows(state)
        state = [_INV_SBOX[b] for b in state]
        _add_round_key(state, round_keys[rnd])
        state = _inv_mix_columns(state)
    state = _inv_shift_rows(state)
    state = [_INV_SBOX[b] for b in state]
    _add_round_key(state, round_keys[0])
    return bytes(state)


def decrypt_bytes(key: str, encrypted: bytes) -> bytes:
    """Decrypt AES-CBC/PKCS#7 data with an Everybody Codes key string."""
    if len(encrypted) == 0 or len(encrypted) % 16 != 0:
        raise ValueError("encrypted data length must be a non-zero multiple of 16 bytes")
    key_bytes = key.encode("utf-8")
    if len(key_bytes) < 16:
        raise ValueError("AES key must be at least 16 UTF-8 bytes long")
    round_keys, nr = _expand_key(key_bytes)
    iv = key_bytes[:16]
    previous = iv
    plaintext = bytearray()
    for offset in range(0, len(encrypted), 16):
        cipher_block = encrypted[offset : offset + 16]
        decrypted = _decrypt_block(cipher_block, round_keys, nr)
        plaintext.extend(a ^ b for a, b in zip(decrypted, previous))
        previous = cipher_block
    pad = plaintext[-1]
    if pad < 1 or pad > 16 or plaintext[-pad:] != bytes([pad]) * pad:
        raise ValueError("invalid PKCS#7 padding (wrong key or corrupted data)")
    return bytes(plaintext[:-pad])


def decrypt(key: str, encrypted_hex: str) -> str:
    """Decrypt a hexadecimal Everybody Codes input and return UTF-8 text."""
    try:
        encrypted = bytes.fromhex(encrypted_hex.strip())
    except ValueError as exc:
        raise ValueError("encrypted input is not valid hexadecimal") from exc
    return decrypt_bytes(key, encrypted).decode("utf-8")


def _read_encrypted(value: str) -> str:
    if value == "-" or value == "":
        return sys.stdin.read()
    path = Path(value)
    if path.is_file():
        return path.read_text(encoding="utf-8")
    return value


def main(argv: list[str]) -> int:
    if len(argv) < 2 or len(argv) > 4:
        print(
            "usage: decode.py KEY [ENCRYPTED|-] [OUTPUT]",
            file=sys.stderr,
        )
        return 2
    key = argv[1]
    encrypted_arg = argv[2] if len(argv) >= 3 else "-"
    try:
        text = decrypt(key, _read_encrypted(encrypted_arg))
    except (ValueError, UnicodeDecodeError) as exc:
        print(f"error: {exc}", file=sys.stderr)
        return 1
    if len(argv) == 4:
        Path(argv[3]).write_text(text, encoding="utf-8", newline="")
    else:
        sys.stdout.write(text)
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
