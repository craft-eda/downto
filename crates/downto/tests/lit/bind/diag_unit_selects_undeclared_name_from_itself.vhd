-- A unit that names itself through its library depends on itself (LRM 13.5),
-- and a name selected from it that it does not declare is an error of its own
-- (LRM 12.3).
-- RUN: not downto bind t.vhd 2>&1 | FileCheck %s
-- CHECK: error[DT0211]: design unit work.w depends on itself
-- CHECK: error[DT0214]: nope is not declared in package work.w
-- CHECK: error[DT0211]: design unit work.e depends on itself
-- CHECK: error[DT0214]: nope is not declared in entity work.e
-- CHECK: error[DT0211]: design unit work.c depends on itself
-- CHECK: error[DT0214]: nope is not declared in configuration work.c
-- CHECK-NOT: error
-- FILE: t.vhd
package w is
  constant a : integer := 1;
  constant b : integer := work.w.nope;
  attribute t : integer;
end package;
entity e is
  generic (g : integer := work.e.nope);
end entity;
architecture a of e is
begin
end architecture;
use work.w.t;
configuration c of e is
  attribute t of c : configuration is work.c.nope;
  for a
  end for;
end configuration;
