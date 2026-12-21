library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use work.adder_pkg.all;

entity tree_adder_tb is
  generic (
    COUNT : positive := 9;
    WIDTH : positive := 5
  );
end entity tree_adder_tb;

architecture sim of tree_adder_tb is
  signal operands : word_array(0 to COUNT - 1)(WIDTH - 1 downto 0);
  signal sum      : std_ulogic_vector(sum_width(COUNT, WIDTH) - 1 downto 0);
begin
  dut : entity work.tree_adder
    generic map (COUNT, WIDTH)
    port map (operands, sum);

  check : process is
    variable expected : natural;
    variable seed     : natural := 7;
  begin
    for trial in 1 to 50 loop
      expected := 0;
      for i in operands'range loop
        seed := (seed * 1103 + 12345) mod 65536;
        operands(i) <= std_ulogic_vector(to_unsigned(seed mod 2 ** WIDTH, WIDTH));
        expected := expected + seed mod 2 ** WIDTH;
      end loop;
      wait for 1 ns;
      assert to_integer(unsigned(sum)) = expected
        report "trial " & integer'image(trial) & ": got " & integer'image(to_integer(unsigned(sum)))
             & " expected " & integer'image(expected)
        severity error;
    end loop;
    operands <= (others => (others => '1'));
    wait for 1 ns;
    assert unsigned(sum) = COUNT * (2 ** WIDTH - 1) report "saturated sum wrong" severity error;
    report "tree_adder: PASS";
    std.env.finish;
  end process check;
end architecture sim;
