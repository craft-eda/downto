-- An element constraint cannot constrain an element subtype that is
-- already constrained (LRM 5.3.2.2).
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: type work.p.words : array (std.standard.natural (base std.standard.integer) range <>) of std.standard.bit_vector(31 downto 0)
-- CHECK-NEXT: implicit "=" [work.p.words, work.p.words return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.p.words, work.p.words return std.standard.boolean]
-- CHECK-NEXT: implicit "&" [work.p.words, work.p.words return work.p.words]
-- CHECK-NEXT: implicit "&" [work.p.words, std.standard.bit_vector return work.p.words]
-- CHECK-NEXT: implicit "&" [std.standard.bit_vector, work.p.words return work.p.words]
-- CHECK-NEXT: implicit "&" [std.standard.bit_vector, std.standard.bit_vector return work.p.words]
-- CHECK-NEXT: subtype work.p.half : work.p.words(0 to 3)(15 downto 0)
-- CHECK-NEXT: t.vhd:100..105: error[DT0309]: the element subtype of bit_vector is already constrained and takes no index constraint
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type words is array (natural range <>) of bit_vector(31 downto 0);
  subtype half is words(0 to 3)(15 downto 0);
end;
