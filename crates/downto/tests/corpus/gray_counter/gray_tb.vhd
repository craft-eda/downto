library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use std.env.finish;

entity gray_tb is
  generic (WIDTH : positive := 5);
end entity gray_tb;

architecture sim of gray_tb is
  package codes is new work.gray_generic_pkg generic map (WIDTH => WIDTH);

  signal clk    : std_ulogic := '0';
  signal rst    : std_ulogic := '1';
  signal enable : std_ulogic := '0';
  signal gray   : codes.code_t;
  signal binary : unsigned(WIDTH - 1 downto 0);

  signal nibble_bin : unsigned(3 downto 0) := (others => '0');
  signal nibble     : std_ulogic_vector(3 downto 0);
  signal word       : std_ulogic_vector(11 downto 0) := (others => '0');
  signal word_bin   : unsigned(11 downto 0);
begin
  clk <= not clk after 5 ns;

  dut : entity work.gray_counter
    generic map (WIDTH => WIDTH)
    port map (clk => clk, rst => rst, enable => enable, gray => gray, binary => binary);

  bridge : entity work.gray_bridge
    port map (nibble_bin, nibble, word, word_bin);

  walk : process is
    variable previous : codes.code_t;
  begin
    wait until falling_edge(clk);
    rst <= '0';
    enable <= '1';
    previous := gray;
    for step in 1 to 2 ** WIDTH loop
      wait until falling_edge(clk);
      assert codes.distance(previous, gray) = 1
        report "step " & integer'image(step) & " changed "
             & integer'image(codes.distance(previous, gray)) & " bits" severity error;
      assert binary = to_unsigned(step mod 2 ** WIDTH, WIDTH) severity error;
      assert codes.to_gray(binary) = gray severity error;
      if step = 2 ** WIDTH - 1 then
        assert gray = codes.LAST report "last code is not 10...0" severity error;
      end if;
      previous := gray;
    end loop;
    assert gray = codes.ZERO report "counter did not wrap" severity error;

    for n in 0 to 15 loop
      nibble_bin <= to_unsigned(n, 4);
      wait for 1 ns;
      word <= (11 downto 4 => '0') & nibble;
      wait for 1 ns;
      assert word_bin = n report "bridge round trip failed for " & integer'image(n) severity error;
    end loop;
    finish;
  end process walk;
end architecture sim;
