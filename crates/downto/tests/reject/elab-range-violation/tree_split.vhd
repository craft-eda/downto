library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

entity adder_tree is
  generic (N : positive := 8; W : positive := 8);
  port (
    terms : in  std_ulogic_vector(N * W - 1 downto 0);
    sum   : out unsigned(W + 7 downto 0)
  );
end entity adder_tree;

architecture rec of adder_tree is
  constant LO : natural := N / 2;
  signal left_sum, right_sum : unsigned(W + 7 downto 0);
begin
  leaf : if N = 1 generate
    sum <= resize(unsigned(terms), W + 8);
  else generate
    l : entity work.adder_tree
      generic map (N => LO, W => W)
      port map (terms => terms(LO * W - 1 downto 0), sum => left_sum);
    r : entity work.adder_tree
      generic map (N => N - LO - 1, W => W)
      port map (terms => terms(N * W - 1 downto LO * W), sum => right_sum);
    sum <= left_sum + right_sum;
  end generate leaf;
end architecture rec;
