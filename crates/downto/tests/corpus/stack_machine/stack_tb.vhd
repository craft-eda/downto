library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use std.env.stop;
use work.stack_pkg.all;

entity stack_tb is
  generic (
    USE_PRODUCT : boolean  := false;
    N           : positive := 6;
    DATA_WIDTH  : positive := 16
  );
end entity stack_tb;

architecture sim of stack_tb is
  function choose(sel : boolean; if_true, if_false : natural) return natural is
  begin
    if sel then
      return if_true;
    end if;
    return if_false;
  end function;

  constant FOLD_OP : byte := choose(USE_PRODUCT, OP_MUL, OP_ADD);
  constant INIT    : natural := choose(USE_PRODUCT, 1, 0);
  constant WANT    : natural := fold_reference(FOLD_OP, INIT, N, DATA_WIDTH);

  signal clk       : std_ulogic := '1';
  signal rst       : std_ulogic := '1';
  signal out_valid : std_ulogic;
  signal out_data  : unsigned(DATA_WIDTH - 1 downto 0);
  signal halted    : std_ulogic;
  signal fault     : std_ulogic;
begin
  clk <= not clk after 4 ns;

  dut : entity work.stack_cpu
    generic map (
      DATA_WIDTH  => DATA_WIDTH,
      STACK_DEPTH => 4,
      PROGRAM     => fold_program(FOLD_OP, INIT, N)
    )
    port map (clk, rst, out_valid, out_data, halted, fault);

  stimulus : process is
  begin
    wait for 20 ns;
    rst <= '0';
    wait until halted = '1' for 10 us;
    assert halted = '1' report "program did not halt" severity failure;
    assert fault = '0' report "stack fault" severity error;
    stop;
  end process stimulus;

  check : process (clk) is
  begin
    if rising_edge(clk) and out_valid = '1' then
      assert out_data = WANT
        report "result " & to_string(to_integer(out_data)) & " /= " & to_string(WANT)
        severity error;
    end if;
  end process check;
end architecture sim;
