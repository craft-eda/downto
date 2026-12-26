-- A package instance declared immediately within a block is a concurrent
-- region, where a relative pathname in its code starts (LRM 8.7), whatever
-- design entity calls it: own is that of the instance, and ^ is the block.
-- As a library unit, the uninstantiated package is in no such region.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: b: block
-- CHECK: u: work.wleaf(a)
-- CHECK: constant c1 : integer = 78
-- CHECK: external constant ^.bc : integer -> :top:b:bc
-- CHECK-NEXT: external constant own : integer -> :top:b:l:own
-- CHECK: v: work.wleaf(a)
-- CHECK: constant c1 : integer = 128
-- CHECK: warning[DT0467]: the relative pathname ^.bc is in a library package
-- CHECK: warning[DT0467]: the relative pathname own is in a library package
-- CHECK-NOT: DT0
-- FILE: t.vhd
package w is
  generic (k : integer);
  constant own : integer := 5 * k;
  impure function g (x : integer) return integer;
end package;
package body w is
  impure function g (x : integer) return integer is
  begin
    return x + << constant ^.bc : integer >> + << constant own : integer >>;
  end function;
end package body;
entity wleaf is
  generic (package p is new work.w generic map (<>));
end entity;
architecture a of wleaf is
  constant bc : integer := 5000;
  constant own : integer := 5000;
  constant c1 : integer := p.g(1);
begin
end architecture;
entity top is
end entity;
architecture a of top is
begin
  b : block
    constant bc : integer := 7;
    package l is new work.w generic map (k => 14);
    package m is new work.w generic map (k => 24);
  begin
    u : entity work.wleaf generic map (p => l);
    v : entity work.wleaf generic map (p => m);
  end block;
end architecture;
