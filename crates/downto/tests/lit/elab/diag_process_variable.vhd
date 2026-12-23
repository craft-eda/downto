-- The initial value of a variable of a process must belong to its subtype
-- (LRM 14.4.2.5): where either depends on a generic or a generate
-- parameter, elaboration checks it for each instance and generated block,
-- with the path of the one where it fails.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   fits: work.leaf(a)
-- CHECK-NEXT:     generic n : positive = 4
-- CHECK-NEXT:     count: process
-- CHECK-NEXT:       variable acc : bit_vector(3 downto 0)
-- CHECK-NEXT:       variable i : integer range 0 to 4
-- CHECK-NEXT:   short: work.leaf(a)
-- CHECK-NEXT:     generic n : positive = 2
-- CHECK-NEXT:     count: process
-- CHECK-NEXT:       variable acc : bit_vector(1 downto 0)
-- CHECK-NEXT:       variable i : integer range 0 to 2
-- CHECK-NEXT:   gen(1): for generate
-- CHECK-NEXT:     constant k : integer = 1
-- CHECK-NEXT:     p: process
-- CHECK-NEXT:       variable x : bit_vector(1 downto 0)
-- CHECK-NEXT:   gen(2): for generate
-- CHECK-NEXT:     constant k : integer = 2
-- CHECK-NEXT:     p: process
-- CHECK-NEXT:       variable x : bit_vector(2 downto 0)
-- CHECK-NEXT: t.vhd:160..166: error[DT0401]: value of length 4 does not match the length 2 of bit_vector (in instance :top:short)
-- CHECK-NEXT: t.vhd:209..210: error[DT0400]: value 4 is outside the range 0 to 2 of integer (in instance :top:short)
-- CHECK-NEXT: t.vhd:495..499: error[DT0401]: value of length 2 does not match the length 3 of bit_vector (in instance :top:gen(2))
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity leaf is
  generic (n : positive := 4);
end entity;
architecture a of leaf is
begin
  count : process is
    variable acc : bit_vector(n - 1 downto 0) := "1111";
    variable i : integer range 0 to n := 4;
  begin
    wait;
  end process;
end architecture;
entity top is
end entity;
architecture rtl of top is
begin
  fits : entity work.leaf;
  short : entity work.leaf generic map (n => 2);
  gen : for k in 1 to 2 generate
    p : process is
      variable x : bit_vector(k downto 0) := "00";
    begin
      wait;
    end process;
  end generate;
end architecture;
