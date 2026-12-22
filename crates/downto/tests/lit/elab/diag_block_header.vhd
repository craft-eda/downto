-- The associations of a block header are checked as those of an instance
-- (LRM 14.3.3.2, 14.3.5), and reported with the block's path.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   port d : in bit_vector(7 downto 0)
-- CHECK-NEXT:   bad: block
-- CHECK-NEXT:     generic w : ?
-- CHECK-NEXT:     port x : in bit_vector(3 downto 0)
-- CHECK-NEXT:     constant c : ?
-- CHECK-NEXT: t.vhd:166..167: error[DT0400]: value 0 is outside the range 1 to 2147483647 of positive (in instance :top:bad)
-- CHECK-NEXT: t.vhd:231..244: error[DT0433]: the actual of port x lacks elements of the port: 4 elements in the port and 3 in its actual (LRM 14.3.5) (in instance :top:bad)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity top is
  port (d : in bit_vector(7 downto 0));
end entity;
architecture rtl of top is
begin
  bad : block is
    generic (w : positive);
    generic map (w => 0);
    port (x : in bit_vector(3 downto 0));
    port map (x => d(2 downto 0));
    constant c : natural := w;
  begin
  end block;
end architecture;
