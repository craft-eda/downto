-- Object declarations: constants (deferred or not), signals, shared variables and files.
-- RUN: downto hir p.vhd | FileCheck %s
-- CHECK: work.p package p.vhd
-- CHECK-NEXT: 0 constant a : (subtype integer) := 1
-- CHECK-NEXT: 1 constant b : (subtype integer) := 1
-- CHECK-NEXT: 2 constant c : (subtype integer) deferred
-- CHECK-NEXT: 3 signal s : (subtype bit)
-- CHECK-NEXT: 4 signal r : (subtype resolved_bit) register
-- CHECK-NEXT: 5 signal t : (subtype resolved_bit) := '0' bus
-- CHECK-NEXT: 6 shared variable v : (subtype counter)
-- CHECK-NEXT: 7 file f : (subtype text) open read_mode is "in.txt"
-- CHECK-NEXT: 8 file g : (subtype text)
-- CHECK-NOT: {{[a-z]}}
-- FILE: p.vhd
package p is
  constant a, b : integer := 1;
  constant c : integer;
  signal s : bit;
  signal r : resolved_bit register;
  signal t : resolved_bit bus := '0';
  shared variable v : counter;
  file f : text open read_mode is "in.txt";
  file g : text;
end package;
