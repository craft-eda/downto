-- An external constant name is the value of its object, or an object outside
-- the unit with a value where it is composite, seen with the index ranges of
-- its subtype indication. An alias of one is the same, in a process, in a block
-- and by a path relative to the block (DS-5, DS-12, LRM 6.6.2, 8.7, 9.2.3).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.leaf(rtl)
-- CHECK: constant k : type 0 = 4 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: constant v : type 2 = "0110" (3 downto 0) at t.vhd:{{[0-9.]+}}
-- CHECK: unit 1: work.top(rtl)
-- CHECK: port i : in type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port o : out type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port r : out type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port b : out type 1, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port c : out type 2, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: block 1 q in 0: block at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: global 0 :top:u:v : type 5 = "0110" (3 downto 0) at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: instance u in block 0: unit 0 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: process p in block 0: process on list i at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: o <= 4
-- CHECK-NEXT: o <= (i + 4) : type 4
-- CHECK-NEXT: o <= 4
-- CHECK-NEXT: b <= global 0 as type 2(i)
-- CHECK-NEXT: b <= global 0(i)
-- CHECK-NEXT: c <= global 0 as type 2
-- CHECK-NEXT: c <= "0110" (0 to 3)
-- CHECK-NEXT: process in block 1: assignment on i at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: r <= (4 + i) : type 4
-- FILE: t.vhd
entity leaf is
  generic (n : natural := 3);
end entity;
architecture rtl of leaf is
  constant k : natural := n + 1;
  constant v : bit_vector(3 downto 0) := "0110";
begin
end architecture;
entity top is
  port (i : in natural; o, r : out natural; b : out bit; c : out bit_vector(0 to 3));
end entity;
architecture rtl of top is
begin
  u : entity work.leaf;
  p : process (i)
    alias lim is << constant .top.u.k : natural >>;
    alias w is << constant .top.u.v : bit_vector(0 to 3) >>;
  begin
    o <= lim;
    o <= i + lim;
    o <= << constant u.k : natural >>;
    b <= w(i);
    b <= << constant u.v : bit_vector(3 downto 0) >>(i);
    c <= w;
    c <= << constant u.v : bit_vector(3 downto 0) >>;
  end process;
  q : block
    alias lim is << constant ^.u.k : natural >>;
  begin
    r <= lim + i;
  end block;
end architecture;
