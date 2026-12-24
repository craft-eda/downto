-- Each instance of a generic package declares a component of its own (LRM
-- 4.9), which an alias seen through the instance denotes too (LRM 6.6.1):
-- a configuration specification for the component of one instance names no
-- instance of the component of the other (LRM 7.3.1).
-- RUN: not downto bind t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:268..270: error[DT0218]: u1 is an instance of component leaf, not of component leaf
-- CHECK-NEXT: t.vhd:302..304: error[DT0218]: u2 is an instance of component leaf, not of component leaf
-- CHECK-NOT: error
-- FILE: t.vhd
package gp is
  generic (type t);
  component leaf is
  end component;
  alias other is leaf;
end package;
package ib is new work.gp generic map (t => bit);
package ii is new work.gp generic map (t => integer);
entity top is
end entity;
architecture a of top is
  for u1 : work.ib.leaf use open;
  for u2 : work.ib.other use open;
begin
  u1 : work.ii.other;
  u2 : work.ii.leaf;
end architecture;
