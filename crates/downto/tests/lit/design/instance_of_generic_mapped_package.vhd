-- A generic-mapped package is one package with values of its own (LRM 4.7).
-- An instantiation cannot name it (LRM 4.9), so u1 is reported and gives the
-- design no declarations, and what gp declares is there once.
-- RUN: not downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: .u1
-- CHECK: constant z of work.top(a).gp :
-- CHECK-NOT: .u1
-- CHECK: error[DT0354]: gp is not an uninstantiated package (LRM 4.7, 4.9)
-- CHECK-NOT: error
-- FILE: t.vhd
entity top is end entity;
architecture a of top is
  package gp is
    generic (k : integer);
    generic map (k => 1);
    constant z : integer := k;
    package inner is
      generic (m : integer);
    end package;
    package ii is new inner generic map (z);
  end package;
  package u1 is new gp generic map (k => 2);
begin
end architecture;
