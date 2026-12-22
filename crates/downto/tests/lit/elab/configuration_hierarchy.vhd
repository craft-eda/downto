-- A configuration declaration configures the hierarchy below its root
-- (LRM 3.4, 14.2): a component configuration binds the instances it names,
-- by label, all or others, and its block configuration applies to the
-- block of the design entity they are bound to; a block configuration of a
-- block statement applies to its block, and one of a for generate
-- statement to the blocks of the values its generate specification gives:
-- all of them without one, those of a discrete range, or that of an
-- expression. An instance no component configuration names keeps its
-- binding (an implicit component configuration), here `open`. The
-- architecture of a default binding under a block configuration is the
-- one the block configuration names (LRM 3.4.2, 3.4.3, 7.3.3).
-- RUN: downto elab --top work.cfg t.vhd | FileCheck %s
-- CHECK: top: work.top(rtl) [configuration cfg]
-- CHECK-NEXT:   m0: work.mid(rtl) [component mid]
-- CHECK-NEXT:     generic n : natural = 3
-- CHECK-NEXT:     signal s : bit
-- CHECK-NEXT:     g(0): for generate
-- CHECK-NEXT:       constant i : integer = 0
-- CHECK-NEXT:       u: work.leaf(b) [component leaf]
-- CHECK-NEXT:         generic w : positive = 1
-- CHECK-NEXT:         port d : in bit
-- CHECK-NEXT:     g(1): for generate
-- CHECK-NEXT:       constant i : integer = 1
-- CHECK-NEXT:       u: work.other(x) [component leaf]
-- CHECK-NEXT:         generic w : positive = 2
-- CHECK-NEXT:         port d : in bit
-- CHECK-NEXT:     g(2): for generate
-- CHECK-NEXT:       constant i : integer = 2
-- CHECK-NEXT:       u: work.other(x) [component leaf]
-- CHECK-NEXT:         generic w : positive = 3
-- CHECK-NEXT:         port d : in bit
-- CHECK-NEXT:     blk: block
-- CHECK-NEXT:       v: unbound [component leaf]
-- CHECK-NEXT:   m1: work.mid(rtl) [component mid]
-- CHECK-NEXT:     generic n : natural = 1
-- CHECK-NEXT:     signal s : bit
-- CHECK-NEXT:     g(0): for generate
-- CHECK-NEXT:       constant i : integer = 0
-- CHECK-NEXT:       u: work.leaf(a) [component leaf]
-- CHECK-NEXT:         generic w : positive = 1
-- CHECK-NEXT:         port d : in bit
-- CHECK-NEXT:     blk: block
-- CHECK-NEXT:       v: work.leaf(a) [component leaf]
-- CHECK-NEXT:         generic w : positive = 2
-- CHECK-NEXT:         port d : in bit
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity leaf is
  generic (w : positive := 1);
  port (d : in bit);
end entity;
architecture a of leaf is
begin
end architecture;
architecture b of leaf is
begin
end architecture;
entity other is
  generic (w : positive := 1);
  port (d : in bit);
end entity;
architecture x of other is
begin
end architecture;
entity mid is
  generic (n : natural := 3);
end entity;
architecture rtl of mid is
  component leaf is
    generic (w : positive := 2);
    port (d : in bit);
  end component;
  signal s : bit;
begin
  g : for i in 0 to n - 1 generate
    u : leaf generic map (w => i + 1) port map (d => s);
  end generate;
  blk : block is
  begin
    v : leaf port map (d => s);
  end block;
end architecture;
architecture alt of mid is
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
  component mid is
    generic (n : natural := 3);
  end component;
begin
  m0 : mid;
  m1 : mid generic map (n => 1);
end architecture;
configuration cfg of top is
  for rtl
    for m0 : mid
      use entity work.mid(rtl);
      for rtl
        for g(0)
          for u : leaf
            use entity work.leaf(b);
          end for;
        end for;
        for g(1 to 2)
          for u : leaf
            use entity work.other(x);
          end for;
        end for;
        for blk
          for v : leaf
            use open;
          end for;
        end for;
      end for;
    end for;
    for m1 : mid
      for rtl
        for g
          for all : leaf
            use entity work.leaf(a);
          end for;
        end for;
        for blk
          for others : leaf
            use entity work.leaf(a);
          end for;
        end for;
      end for;
    end for;
  end for;
end configuration;
