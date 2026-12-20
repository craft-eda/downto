-- An index constraint on the outer array leaves an unbounded element open.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: type work.e(a).words : array (std.standard.natural (base std.standard.integer) range <>) of std.standard.bit_vector
-- CHECK-NEXT: implicit "=" [work.e(a).words, work.e(a).words return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.e(a).words, work.e(a).words return std.standard.boolean]
-- CHECK-NEXT: implicit "&" [work.e(a).words, work.e(a).words return work.e(a).words]
-- CHECK-NEXT: implicit "&" [work.e(a).words, std.standard.bit_vector return work.e(a).words]
-- CHECK-NEXT: implicit "&" [std.standard.bit_vector, work.e(a).words return work.e(a).words]
-- CHECK-NEXT: implicit "&" [std.standard.bit_vector, std.standard.bit_vector return work.e(a).words]
-- CHECK-NEXT: signal work.e(a).mem : work.e(a).words(0 to 15)
-- CHECK-NEXT: t.vhd:111..125: error[DT0311]: a signal must have a fully constrained subtype, and words is not fully constrained here
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is end;
architecture a of e is
  type words is array (natural range <>) of bit_vector;
  signal mem : words(0 to 15);
begin
end;
