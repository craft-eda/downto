-- The header of a package associates its interface package with an instance
-- that the package two levels around it declares (LRM 4.7). Seen through the
-- instances of both, the interface package is the instance of the outer one
-- (LRM 4.9, 6.5.5): c = 5.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK-NEXT:   constant r : integer = 5
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  package h is
    generic (k : integer);
    constant c : integer := k;
  end package;
  package n is
    generic (m : integer);
    package i is new h generic map (k => m);
    package q is
      generic (z : integer);
      package hm is
        generic (package ip is new h generic map (<>));
        generic map (ip => i);
      end package;
    end package;
    package qi is new q generic map (z => 3);
  end package;
end package;
entity top is end entity;
architecture a of top is
  package ni is new work.p.n generic map (m => 5);
  constant r : integer := ni.qi.hm.ip.c;   -- 5
begin end architecture;
