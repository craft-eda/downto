-- A type mark in parentheses is no actual of a generic type of a package
-- instance either (LRM 6.3, 6.5.7.2): what the instance declares of that type
-- is unknown because of the error, with no warning beside it (DS-12).
-- RUN: not downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unknown [[U:[0-9]+]]: the subtype of signal v: error, DT0350 at t.vhd:172..177: the actual of a generic type must be a subtype indication, and this expression is none (LRM 6.5.7.2)
-- CHECK: signal v : unknown [[U]]
-- CHECK-NOT: warning[
-- CHECK: t.vhd:172..177: error[DT0350]
-- CHECK-NOT: warning[
-- FILE: t.vhd
package gp is
  generic (type t);
end package;
entity top is
end entity;
architecture a of top is
  constant k : integer := 1;
  package p is new work.gp generic map (t => (bit));
  signal v : p.t;
begin
end architecture;
