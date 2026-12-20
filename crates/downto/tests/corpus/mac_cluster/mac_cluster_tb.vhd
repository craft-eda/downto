library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use std.env.finish;
use work.mac_types.all;

entity mac_cluster_tb is
  generic (
    LANES : positive range 2 to 16 := 4;
    WIDTH : positive := 8;
    TAPS  : positive := 4
  );
end entity mac_cluster_tb;

architecture sim of mac_cluster_tb is
  function guard_bits(count : positive) return natural is
  begin
    for g in 0 to 31 loop
      if 2 ** g >= count then
        return g;
      end if;
    end loop;
    return 31;
  end function;

  constant ACC_BITS : positive := 2 * WIDTH + guard_bits(TAPS);
  constant TOP      : signed(WIDTH - 1 downto 0) := to_signed(2 ** (WIDTH - 1) - 1, WIDTH);
  constant STEPS    : positive := 4 * 2 ** guard_bits(TAPS) + 1;

  signal clk      : std_ulogic := '0';
  signal clr      : std_ulogic := '1';
  signal a_in     : signed_array(0 to LANES - 1)(WIDTH - 1 downto 0) := (others => TOP);
  signal b_in     : signed_array(0 to LANES - 1)(WIDTH - 1 downto 0) := (others => TOP);
  signal acc_out  : signed_array(0 to LANES - 1)(ACC_BITS - 1 downto 0);
  signal overflow : std_ulogic_vector(0 to LANES - 1);
  signal stop     : boolean := false;
begin
  clk <= not clk after 5 ns when not stop;

  dut : configuration work.mac_cluster_sat
    generic map (LANES => LANES, WIDTH => WIDTH, TAPS => TAPS)
    port map (clk => clk, clr => clr, a_in => a_in, b_in => b_in, acc_out => acc_out, overflow => overflow);

  stimulus : process is
    constant PRODUCT : integer := to_integer(TOP) * to_integer(TOP);
    constant LIMIT   : signed(ACC_BITS - 1 downto 0) := '0' & signed'(ACC_BITS - 2 downto 0 => '1');
    variable model   : signed(ACC_BITS - 1 downto 0) := (others => '0');
  begin
    wait until rising_edge(clk);
    clr <= '0';
    for n in 1 to STEPS loop
      wait until rising_edge(clk);
      model := model + to_signed(PRODUCT, ACC_BITS);
    end loop;
    wait for 1 ns;
    assert overflow = (overflow'range => '1') report "every lane must overflow" severity failure;
    assert acc_out(0) = LIMIT report "lane 0 did not saturate" severity failure;
    for i in 1 to LANES - 1 loop
      assert acc_out(i) = model report "lane " & integer'image(i) & " did not wrap" severity failure;
    end loop;
    stop <= true;
    finish;
  end process stimulus;
end architecture sim;
