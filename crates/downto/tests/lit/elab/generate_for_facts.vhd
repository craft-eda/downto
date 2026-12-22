-- The facts of generated blocks: a scope per block, named by its value, and
-- the instances and signals inside it (LRM 14.5.3, 16.2.5).
-- RUN: downto elab --format=facts --top work.top t.vhd | FileCheck %s
-- CHECK: bounds :top s (7 downto 0)
-- CHECK-NEXT: bounds :top:up(1) t (1 downto 0)
-- CHECK-NEXT: bounds :top:up(1):u d (1 downto 0)
-- CHECK-NEXT: bounds :top:up(2) t (3 downto 0)
-- CHECK-NEXT: bounds :top:up(2):u d (3 downto 0)
-- CHECK-NEXT: generic :top n 2
-- CHECK-NEXT: generic :top:up(1):u w 2
-- CHECK-NEXT: generic :top:up(2):u w 4
-- CHECK-NEXT: instance :top top(rtl)
-- CHECK-NEXT: instance :top:up(1):u leaf(a)
-- CHECK-NEXT: instance :top:up(2):u leaf(a)
-- CHECK-NEXT: port :top:up(1):u d in
-- CHECK-NEXT: port :top:up(2):u d in
-- CHECK-NEXT: scope :top
-- CHECK-NEXT: scope :top:down(1)
-- CHECK-NEXT: scope :top:down(1):inner(0)
-- CHECK-NEXT: scope :top:down(2)
-- CHECK-NEXT: scope :top:down(2):inner(0)
-- CHECK-NEXT: scope :top:down(2):inner(1)
-- CHECK-NEXT: scope :top:hue(blue)
-- CHECK-NEXT: scope :top:hue(green)
-- CHECK-NEXT: scope :top:up(1)
-- CHECK-NEXT: scope :top:up(1):u
-- CHECK-NEXT: scope :top:up(2)
-- CHECK-NEXT: scope :top:up(2):u
-- CHECK-NEXT: signal :top s
-- CHECK-NEXT: signal :top:up(1) t
-- CHECK-NEXT: signal :top:up(2) t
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
