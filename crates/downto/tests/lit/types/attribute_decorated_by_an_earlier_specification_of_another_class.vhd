-- An attribute name is decorated when any specification naming its entity
-- comes before it (LRM 7.2): here `others` for signals precedes the use,
-- and a later `all` for constants does not move it after the use.
-- RUN: downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: attribute work.p.att : std.standard.integer
-- CHECK-NEXT: signal work.p.s : std.standard.bit
-- CHECK-NEXT: constant work.p.u : std.standard.integer
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  attribute att : integer;
  signal s : bit;
  attribute att of others : signal is 1;
  constant u : integer := s'att;
  attribute att of all : constant is 2;
end package;
