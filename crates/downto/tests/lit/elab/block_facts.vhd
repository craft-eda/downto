-- Each block is a scope of its own; the generics and ports of a block
-- header give no facts, nor does the implicit signal GUARD, and the
-- signals the block declares do.
-- RUN: downto elab --format=facts --top work.top t.vhd | FileCheck %s
-- CHECK: bounds :top clk -
-- CHECK-NEXT: bounds :top d (7 downto 0)
-- CHECK-NEXT: bounds :top en -
-- CHECK-NEXT: bounds :top:b inner (7 downto 0)
-- CHECK-NEXT: instance :top top(rtl)
-- CHECK-NEXT: port :top clk in
-- CHECK-NEXT: port :top d in
-- CHECK-NEXT: scope :top
-- CHECK-NEXT: scope :top:b
-- CHECK-NEXT: scope :top:b:nested
-- CHECK-NEXT: signal :top en
-- CHECK-NEXT: signal :top:b inner
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity top is
  port (clk : in bit; d : in bit_vector(7 downto 0));
end entity;
architecture rtl of top is
  signal en : boolean;
begin
  b : block (en) is
    generic (w : positive; init : bit := '1');
    generic map (w => 4);
    port (x : in bit_vector(w - 1 downto 0); y : in bit_vector);
    port map (x => d(3 downto 0), y => d);
    constant twice : natural := w * 2;
    signal inner : bit_vector(twice - 1 downto 0);
  begin
    nested : block is
      constant again : natural := twice + 1;
    begin
    end block;
  end block;
end architecture;
