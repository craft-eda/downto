-- The declarative part of a process is elaborated with its block (LRM
-- 14.4.1): a constant with its value, a variable with its subtype, each in
-- the environment of the instance or of the block a generate statement
-- produces (14.5.3), so a process in a generated block has declarations of
-- its own in each.
-- RUN: downto elab --top work.top t.vhd | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   u: work.leaf(a)
-- CHECK-NEXT:     generic n : positive = 2
-- CHECK-NEXT:     signal s : bit_vector(1 downto 0)
-- CHECK-NEXT:     count: process
-- CHECK-NEXT:       constant top : natural = 3
-- CHECK-NEXT:       variable acc : bit_vector(1 downto 0)
-- CHECK-NEXT:       variable i : integer range 0 to 3
-- CHECK-NEXT:       drives s
-- CHECK-NEXT:   gen(1): for generate
-- CHECK-NEXT:     constant k : integer = 1
-- CHECK-NEXT:     p: process
-- CHECK-NEXT:       variable x : bit_vector(1 downto 0)
-- CHECK-NEXT:       constant c : integer = 10
-- CHECK-NEXT:   gen(2): for generate
-- CHECK-NEXT:     constant k : integer = 2
-- CHECK-NEXT:     p: process
-- CHECK-NEXT:       variable x : bit_vector(1 downto 0)
-- CHECK-NEXT:       constant c : integer = 20
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity leaf is
  generic (n : positive := 4);
end entity;
architecture a of leaf is
  signal s : bit_vector(n - 1 downto 0);
begin
  count : process is
    constant top : natural := 2 * n - 1;
    variable acc : bit_vector(n - 1 downto 0) := (others => '1');
    variable i : integer range 0 to top := top;
    alias low : bit is s(0);
  begin
    s <= acc;
    wait;
  end process;
end architecture;
entity top is
end entity;
architecture rtl of top is
begin
  u : entity work.leaf generic map (n => 2);
  gen : for k in 1 to 2 generate
    p : process is
      variable x : bit_vector(1 downto 0) := (others => '0');
      constant c : integer := k * 10;
    begin
      wait;
    end process;
  end generate;
end architecture;
