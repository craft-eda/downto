library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use work.adder_pkg.all;

-- Balanced adder tree that instantiates itself on each half of the operands.
entity tree_adder is
  generic (
    COUNT : positive;
    WIDTH : positive
  );
  port (
    operands : in  word_array(0 to COUNT - 1)(WIDTH - 1 downto 0);
    sum      : out std_ulogic_vector(sum_width(COUNT, WIDTH) - 1 downto 0)
  );
end entity tree_adder;

architecture recursive of tree_adder is
begin
  split : if leaf : COUNT = 1 generate
    sum <= operands(0);
  elsif pair : COUNT = 2 generate
    sum <= std_ulogic_vector(resize(unsigned(operands(0)), sum'length)
                             + resize(unsigned(operands(1)), sum'length));
  else halves : generate
    constant LO : positive := COUNT / 2;
    constant HI : positive := COUNT - LO;
    signal lo_sum : std_ulogic_vector(sum_width(LO, WIDTH) - 1 downto 0);
    signal hi_sum : std_ulogic_vector(sum_width(HI, WIDTH) - 1 downto 0);
  begin
    lower : entity work.tree_adder
      generic map (COUNT => LO, WIDTH => WIDTH)
      port map (operands => operands(0 to LO - 1), sum => lo_sum);

    upper : entity work.tree_adder
      generic map (COUNT => HI, WIDTH => WIDTH)
      port map (operands => operands(LO to COUNT - 1), sum => hi_sum);

    sum <= std_ulogic_vector(resize(unsigned(lo_sum), sum'length)
                             + resize(unsigned(hi_sum), sum'length));
  end halves;
  end generate split;
end architecture recursive;

library ieee;
use ieee.std_logic_1164.all;
use work.adder_pkg.all;

-- Registered wrapper with a flat input bus, as a synthesis top would see it.
entity popcount_sum is
  generic (
    COUNT : positive := 12;
    WIDTH : positive := 6
  );
  port (
    clk    : in  std_ulogic;
    flat   : in  std_ulogic_vector(COUNT * WIDTH - 1 downto 0);
    result : out std_ulogic_vector(sum_width(COUNT, WIDTH) - 1 downto 0)
  );
end entity popcount_sum;

architecture rtl of popcount_sum is
  signal words : word_array(0 to COUNT - 1)(WIDTH - 1 downto 0);
  signal total : std_ulogic_vector(result'range);
begin
  unpack : for i in words'range generate
    words(i) <= flat((i + 1) * WIDTH - 1 downto i * WIDTH);
  end generate unpack;

  tree : entity work.tree_adder
    generic map (COUNT => COUNT, WIDTH => WIDTH)
    port map (operands => words, sum => total);

  result <= total when rising_edge(clk);
end architecture rtl;
