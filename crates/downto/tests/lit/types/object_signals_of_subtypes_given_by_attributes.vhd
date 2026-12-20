-- A subtype declared by 'SUBTYPE or 'ELEMENT takes its constraint from the
-- prefix, which may be the bounds of a constant's value, so signals of it
-- are fully constrained (LRM 16.2).
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: type work.e(a).words : array (std.standard.natural (base std.standard.integer) range <>) of std.standard.bit_vector
-- CHECK-NEXT: implicit "=" [work.e(a).words, work.e(a).words return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.e(a).words, work.e(a).words return std.standard.boolean]
-- CHECK-NEXT: implicit "&" [work.e(a).words, work.e(a).words return work.e(a).words]
-- CHECK-NEXT: implicit "&" [work.e(a).words, std.standard.bit_vector return work.e(a).words]
-- CHECK-NEXT: implicit "&" [std.standard.bit_vector, work.e(a).words return work.e(a).words]
-- CHECK-NEXT: implicit "&" [std.standard.bit_vector, std.standard.bit_vector return work.e(a).words]
-- CHECK-NEXT: subtype work.e(a).byte_words : work.e(a).words(open)(7 downto 0)
-- CHECK-NEXT: constant work.e(a).msg : std.standard.string
-- CHECK-NEXT: subtype work.e(a).byte : std.standard.bit_vector
-- CHECK-NEXT: subtype work.e(a).text : std.standard.string
-- CHECK-NEXT: signal work.e(a).b : work.e(a).byte (base std.standard.bit_vector)
-- CHECK-NEXT: signal work.e(a).t : work.e(a).text (base std.standard.string)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is end;
architecture a of e is
  type words is array (natural range <>) of bit_vector;
  subtype byte_words is words(open)(7 downto 0);
  constant msg : string := "hello";
  subtype byte is byte_words'element;
  subtype text is msg'subtype;
  signal b : byte;
  signal t : text;
begin
end;
