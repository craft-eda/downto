-- A for generate statement represents one block per value of its discrete
-- range, in order, each with the parameter as a constant of that value and
-- of the range's base type, and its own declarations (LRM 11.8, 14.5.3).
-- The block's path names the value, an enumeration literal in lower case
-- (LRM 16.2.5). A null range gives no block.
-- RUN: downto elab --top work.top t.vhd | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   generic n : natural = 2
-- CHECK-NEXT:   signal s : bit_vector(7 downto 0)
-- CHECK-NEXT:   up(1): for generate
-- CHECK-NEXT:     constant i : integer = 1
-- CHECK-NEXT:     constant w : positive = 2
-- CHECK-NEXT:     signal t : bit_vector(1 downto 0)
-- CHECK-NEXT:     u: work.leaf(a)
-- CHECK-NEXT:       generic w : positive = 2
-- CHECK-NEXT:       port d : in bit_vector(1 downto 0)
-- CHECK-NEXT:   up(2): for generate
-- CHECK-NEXT:     constant i : integer = 2
-- CHECK-NEXT:     constant w : positive = 4
-- CHECK-NEXT:     signal t : bit_vector(3 downto 0)
-- CHECK-NEXT:     u: work.leaf(a)
-- CHECK-NEXT:       generic w : positive = 4
-- CHECK-NEXT:       port d : in bit_vector(3 downto 0)
-- CHECK-NEXT:   down(2): for generate
-- CHECK-NEXT:     constant j : integer = 2
-- CHECK-NEXT:     inner(0): for generate
-- CHECK-NEXT:       constant k : integer = 0
-- CHECK-NEXT:     inner(1): for generate
-- CHECK-NEXT:       constant k : integer = 1
-- CHECK-NEXT:   down(1): for generate
-- CHECK-NEXT:     constant j : integer = 1
-- CHECK-NEXT:     inner(0): for generate
-- CHECK-NEXT:       constant k : integer = 0
-- CHECK-NEXT:   hue(green): for generate
-- CHECK-NEXT:     constant c : colour = green
-- CHECK-NEXT:     constant p : natural = 1
-- CHECK-NEXT:   hue(blue): for generate
-- CHECK-NEXT:     constant c : colour = blue
-- CHECK-NEXT:     constant p : natural = 2
-- CHECK-NEXT:   none: for generate, no block
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity leaf is
  generic (w : positive);
  port (d : in bit_vector(w - 1 downto 0));
end entity;
architecture a of leaf is
begin
end architecture;
entity top is
  generic (n : natural := 2);
end entity;
architecture rtl of top is
  type colour is (Red, Green, Blue);
  signal s : bit_vector(7 downto 0);
begin
  up : for i in 1 to n generate
    constant w : positive := i * 2;
    signal t : bit_vector(w - 1 downto 0);
  begin
    u : entity work.leaf generic map (w => w) port map (d => t);
  end generate;
  down : for j in n downto 1 generate
    inner : for k in 0 to j - 1 generate
    end generate;
  end generate;
  hue : for c in Green to Blue generate
    constant p : natural := colour'pos(c);
  begin
  end generate;
  none : for i in 1 to 0 generate
    u : entity work.leaf generic map (w => 0) port map (d => s);
  end generate;
end architecture;
