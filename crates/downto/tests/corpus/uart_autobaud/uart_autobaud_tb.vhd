-- Sends the sync character at an arbitrary bit rate, then a message and
-- one damaged character, and checks the echoed upper-case text.
library ieee;
use ieee.std_logic_1164.all;
library uart_lib;
use uart_lib.uart_pkg.all;

entity uart_autobaud_tb is
  generic (
    BIT_TIME : time     := 1 us;
    PARITY   : parity_t := PARITY_NONE;
    MESSAGE  : string   := "hello, vhdl-2008!"
  );
end entity uart_autobaud_tb;

architecture sim of uart_autobaud_tb is
  constant CLK_PERIOD : time := 20 ns;

  signal clk      : std_ulogic := '0';
  signal rst      : std_ulogic := '1';
  signal running  : boolean := true;
  signal to_dut   : std_ulogic := '1';
  signal from_dut : std_ulogic;
  signal locked   : std_ulogic;
  signal divisor  : divisor_t;
  signal errors   : natural;
  signal echoed   : natural := 0;

  -- damage selects the fault: a wrong parity bit when parity is in use,
  -- otherwise a stop bit that is low for its first three quarters.
  procedure send(signal   line   : out std_ulogic;
                 constant c      : in  character;
                 constant damage : in  boolean := false) is
    constant BYTE : byte_t := to_byte(c);
  begin
    line <= '0';
    wait for BIT_TIME;
    for i in BYTE'reverse_range loop
      line <= BYTE(i);
      wait for BIT_TIME;
    end loop;
    if PARITY /= PARITY_NONE then
      if damage then
        line <= not parity_of(BYTE, PARITY);
      else
        line <= parity_of(BYTE, PARITY);
      end if;
      wait for BIT_TIME;
    end if;
    if damage and PARITY = PARITY_NONE then
      line <= '0';
      wait for BIT_TIME * 3 / 4;
      line <= '1';
      wait for BIT_TIME / 4;
    else
      line <= '1';
      wait for BIT_TIME;
    end if;
    -- Idle gap so that the echo keeps pace.
    wait for 2 * BIT_TIME;
  end procedure send;
begin
  clk <= not clk after CLK_PERIOD / 2 when running;
  rst <= '0' after 10 * CLK_PERIOD;

  dut : entity work.uart_echo
    generic map (PARITY => PARITY)
    port map (clk => clk, rst => rst, rx_pin => to_dut, tx_pin => from_dut,
              locked => locked, divisor => divisor, errors => errors);

  host : process is
  begin
    wait until rst = '0';
    wait for 5 * BIT_TIME;
    send(to_dut, SYNC_CHAR);
    wait until locked = '1' for 4 * BIT_TIME;
    assert locked = '1' report "no lock after the sync character" severity failure;
    report "measured " & integer'image(divisor) & " clocks per bit";
    assert abs (divisor * CLK_PERIOD - BIT_TIME) <= CLK_PERIOD
      report "divisor " & integer'image(divisor) & " does not match " & time'image(BIT_TIME)
      severity failure;
    for i in MESSAGE'range loop
      send(to_dut, MESSAGE(i));
      if i = MESSAGE'left + 4 then
        send(to_dut, '#', damage => true);
      end if;
    end loop;
    wait;
  end process host;

  terminal : process is
    variable byte : byte_t;
    variable bit_value : std_ulogic;
  begin
    for i in MESSAGE'range loop
      wait until from_dut = '0';
      wait for BIT_TIME / 2;
      assert from_dut = '0' report "short start bit" severity failure;
      for b in 0 to 7 loop
        wait for BIT_TIME;
        byte(b) := from_dut;
      end loop;
      if PARITY /= PARITY_NONE then
        wait for BIT_TIME;
        bit_value := from_dut;
        assert bit_value = parity_of(byte, PARITY) report "bad echo parity" severity failure;
      end if;
      wait for BIT_TIME;
      assert from_dut = '1' report "missing stop bit" severity failure;
      assert to_char(byte) = upper(MESSAGE(i))
        report "echo " & integer'image(i) & " is '" & to_char(byte) & "', expected '"
               & upper(MESSAGE(i)) & "'"
        severity failure;
      echoed <= i;
    end loop;
    wait for 20 * BIT_TIME;
    assert errors = 1 report integer'image(errors) & " receive errors" severity failure;
    assert from_dut = '1' and from_dut'stable(15 * BIT_TIME)
      report "echo after the end of the message" severity failure;
    report "uart_autobaud: PASS";
    running <= false;
    std.env.finish;
  end process terminal;
end architecture sim;
