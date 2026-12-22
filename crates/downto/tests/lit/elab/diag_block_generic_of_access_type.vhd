-- A generic of a block statement or a local generic of a component cannot
-- be of an access type either (LRM 6.5.2, DT0311): its default allocates
-- storage that belongs to one evaluation (9.3.7), so the value is not
-- kept. The generic shows ?, the block's other declarations elaborate, and
-- the entity generic that takes the local generic's value is left unknown.
-- RUN: not downto elab --top work.e t.vhd 2>&1 | FileCheck %s
-- CHECK: e: work.e(a)
-- CHECK-NEXT:   b: block
-- CHECK-NEXT:     generic bad_g : ?
-- CHECK-NEXT:     constant ok_k : integer = 2
-- CHECK-NEXT:   u: work.leaf(a) [component leaf]
-- CHECK-NEXT:     generic n : integer = 1
-- CHECK-NEXT:     generic bad_l : ?
-- CHECK-NEXT: t.vhd:123..125: error[DT0311]: a constant cannot be of access type ip
-- CHECK-NEXT: t.vhd:312..314: error[DT0311]: a constant cannot be of access type ip
-- CHECK-NEXT: t.vhd:395..397: error[DT0311]: a constant cannot be of access type ip
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type ip is access integer;
end package;
use work.p.all;
entity leaf is
  generic (n : integer := 1; bad_l : ip);
end entity;
architecture a of leaf is
begin
end architecture;
use work.p.all;
entity e is
end entity;
architecture a of e is
  component leaf is
    generic (n : integer := 1; bad_l : ip := new integer'(4));
  end component;
begin
  b : block is
    generic (bad_g : ip := new integer'(3));
    constant ok_k : integer := 2;
  begin
  end block;
  u : leaf;
end architecture;
