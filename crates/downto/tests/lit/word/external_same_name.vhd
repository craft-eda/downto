-- A signal of a package that a block declares is another object than the signal of
-- the block with its name, which an external name without the package denotes
-- (WS-10, WS-11, LRM 4.7, 8.7).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.leaf(rtl)
-- CHECK: signal s : type 0, unresolved = '1' at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: signal s of work.leaf(rtl).q : type 2, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: sources of s: external in :top:u by :top; unresolved
-- CHECK: unit 1: work.top(rtl)
-- CHECK: port c : in type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port d : in type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: global 0 :top:u:s : type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: instance u in block 0: unit 0 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: register :top:u:s : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from '0' to '1': d
-- CHECK-NEXT: initial: 1, given
-- CHECK-NEXT: sources of :top:u:s: item 0; unresolved
-- FILE: t.vhd
entity leaf is
end entity;
architecture rtl of leaf is
  signal s : bit := '1';
  package q is
    signal s : bit_vector(1 downto 0);
  end package;
begin
end architecture;
entity top is
  port (c, d : in bit);
end entity;
architecture rtl of top is
begin
  u : entity work.leaf;
  process (c)
  begin
    if c = '1' and c'event then
      << signal u.s : bit >> <= d;
    end if;
  end process;
end architecture;
