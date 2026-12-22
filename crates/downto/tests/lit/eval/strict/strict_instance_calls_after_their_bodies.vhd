-- Under --strict, calls into instances whose bodies are elaborated before
-- the call report nothing: an instance declared in a package body, an
-- architecture or a block has its body right after the instantiation
-- (LRM 4.4, 4.9), and an instance declared in a package is called here
-- from another package or from a function of the body called later
-- (LRM 14.4.2.1).
-- RUN: downto eval --strict t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT:   constant work.e(a).c5 = 6
-- CHECK-NEXT:   constant work.e(a).w5 = 5
-- CHECK-NEXT:   constant work.e(a).blk.c7 = 8
-- CHECK-NEXT: work.fns package t.vhd
-- CHECK-NEXT: work.fns package body t.vhd
-- CHECK-NEXT:   constant work.fns(body).e2 = 3
-- CHECK-NEXT:   constant work.fns(body).w6 = 6
-- CHECK-NEXT: work.gp package t.vhd
-- CHECK-NEXT: work.gp package body t.vhd
-- CHECK-NEXT: work.host package t.vhd
-- CHECK-NEXT: work.host package body t.vhd
-- CHECK-NEXT: work.v package t.vhd
-- CHECK-NEXT:   constant work.v.a = 4
-- CHECK-NEXT:   constant work.v.b = 3
-- CHECK-NEXT:   constant work.v.c = 13
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package gp is
  generic (constant W : natural := 4);
  function bsv return integer;
end;
package body gp is
  function bsv return integer is
  begin
    return W;
  end;
end;
package fns is
  function addn generic (constant k : integer) parameter (x : integer) return integer;
end;
package body fns is
  function addn generic (constant k : integer) parameter (x : integer) return integer is
  begin
    return x + k;
  end;
  function add2 is new addn generic map (k => 2);
  constant e2 : integer := add2(1);
  package p6 is new work.gp generic map (W => 6);
  constant w6 : integer := p6.bsv;
end;
use work.fns.all;
package host is
  package inner is new work.gp generic map (W => 3);
  function add3 is new addn generic map (k => 3);
  function g return integer;
end;
package body host is
  function g return integer is
  begin
    return add3(1);
  end;
end;
package v is
  constant a : integer := work.host.g;
  constant b : integer := work.host.inner.bsv;
  constant c : integer := work.host.add3(10);
end;
use work.fns.all;
entity e is end;
architecture a of e is
  function add5 is new addn generic map (k => 5);
  package p5 is new work.gp generic map (W => 5);
  constant c5 : integer := add5(1);
  constant w5 : integer := p5.bsv;
begin
  blk : block
    function add7 is new addn generic map (k => 7);
    constant c7 : integer := add7(1);
  begin
  end block;
end;
