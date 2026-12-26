-- Generic maps in binding indications, both of configuration specifications and
-- of component configurations: the actual of a generic package is an instance
-- of the package that its declaration names (LRM 6.5.7.2, 7.3.2.1). i1 is one,
-- i2 is an instance of another package, and h is no instance.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:524..531: error[DT0350]: i2 is not an instance of the package of generic p (LRM 6.5.7.2)
-- CHECK-NEXT: t.vhd:586..592: error[DT0350]: h is not a package instance (LRM 6.5.7.2)
-- CHECK-NEXT: t.vhd:750..757: error[DT0350]: i2 is not an instance of the package of generic p (LRM 6.5.7.2)
-- CHECK-NOT: error
-- FILE: t.vhd
package g is
  generic (w : natural);
end package;
package h is
  generic (w : natural);
end package;
package i1 is new work.g generic map (w => 1);
package i2 is new work.h generic map (w => 2);
entity leaf is
  generic (package p is new work.g generic map (<>));
end entity;
architecture a of leaf is
begin
end architecture;
entity top is end entity;
architecture a of top is
  component c is end component;
  for u1 : c use entity work.leaf generic map (p => work.i1);
  for u2 : c use entity work.leaf generic map (p => work.i2);
  for u3 : c use entity work.leaf generic map (p => work.h);
begin
  u1 : c;
  u2 : c;
  u3 : c;
  u4 : c;
end architecture;
configuration cfg of top is
  for a
    for u4 : c
      use entity work.leaf generic map (work.i2);
    end for;
  end for;
end configuration;
