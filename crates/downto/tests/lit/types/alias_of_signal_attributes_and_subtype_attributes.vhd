-- The implicit signals 'DELAYED, 'STABLE, 'QUIET and 'TRANSACTION
-- (LRM 16.2.4), with or without a parameter, denote signals an alias may
-- name: 'DELAYED has the prefix's subtype, 'STABLE and 'QUIET are BOOLEAN
-- and 'TRANSACTION is BIT. 'SUBTYPE and 'ELEMENT denote subtypes, so their
-- aliases are aliases of subtypes.
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: signal work.e(a).b : std.standard.bit
-- CHECK-NEXT: signal work.e(a).s : std.standard.bit_vector(3 downto 0)
-- CHECK-NEXT: alias work.e(a).st : object std.standard.boolean
-- CHECK-NEXT: alias work.e(a).st2 : object std.standard.boolean
-- CHECK-NEXT: alias work.e(a).qu : object std.standard.boolean
-- CHECK-NEXT: alias work.e(a).tr : object std.standard.bit
-- CHECK-NEXT: alias work.e(a).d1 : object std.standard.bit
-- CHECK-NEXT: alias work.e(a).d2 : object std.standard.bit
-- CHECK-NEXT: alias work.e(a).tt : subtype std.standard.bit_vector
-- CHECK-NEXT: brings "=" "/=" "<" "<=" ">" ">=" "&" minimum maximum "and" "or" "nand" "nor" "xor" "xnor" "not" "sll" "srl" "sla" "sra" "rol" "ror" "?=" "?/=" to_string to_bstring to_binary_string to_ostring to_octal_string to_hstring to_hex_string
-- CHECK-NEXT: alias work.e(a).te : subtype std.standard.bit
-- CHECK-NEXT: brings '0' '1' "=" "/=" "<" "<=" ">" ">=" minimum maximum to_string "and" "or" "nand" "nor" "xor" "xnor" "not" "?=" "?/=" "?<" "?<=" "?>" "?>=" "??" rising_edge falling_edge
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is end;
architecture a of e is
  signal b : bit;
  signal s : bit_vector(3 downto 0);
  alias st is b'stable;
  alias st2 is b'stable(2 ns);
  alias qu is b'quiet;
  alias tr is b'transaction;
  alias d1 is b'delayed;
  alias d2 : bit is b'delayed(1 ns);
  alias tt is s'subtype;
  alias te is s'element;
begin
end;
