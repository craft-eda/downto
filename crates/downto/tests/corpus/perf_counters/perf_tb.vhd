library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use std.env.finish;
use work.perf_pkg.all;

entity perf_tb is
  generic (PORTS : positive := 3; LIMITER : limiter_kind_t := BUCKET);
end entity perf_tb;

architecture sim of perf_tb is
  constant PERIOD  : time := 10 ns;
  constant CREDITS : positive := 64;

  signal clk      : std_ulogic := '0';
  signal rst      : std_ulogic := '1';
  signal valid    : std_ulogic_vector(PORTS - 1 downto 0) := (others => '0');
  signal length   : unsigned(7 downto 0) := (others => '0');
  signal drain    : std_ulogic := '0';
  signal accepted : std_ulogic_vector(PORTS - 1 downto 0);
  signal throttled : std_ulogic_vector(PORTS - 1 downto 0);
  signal done     : boolean := false;
begin
  clk <= not clk after PERIOD / 2 when not done;

  dut : configuration work.ingress_deploy
    generic map (PORTS => PORTS, CREDITS => CREDITS, LIMITER => LIMITER)
    port map (clk => clk, rst => rst, valid => valid, length => length, drain => drain,
              accepted => accepted, throttled => throttled);

  stimulus : process is
    alias port0 is << variable .perf_tb.dut.port_gen(0).stats : stats_t >>;
    alias last_port is << variable .perf_tb.dut.port_gen(PORTS - 1).stats : stats_t >>;
    variable totals : counter_array;
    constant LENGTHS : header_bytes(0 to 4) := (others => x"14");

    procedure send(p : natural; bytes : natural) is
    begin
      valid(p) <= '1';
      length <= to_unsigned(bytes, length'length);
      wait until rising_edge(clk);
      valid(p) <= '0';
    end procedure;
  begin
    wait for 3 * PERIOD;
    wait until rising_edge(clk);
    rst <= '0';

    for i in LENGTHS'range loop
      send(0, to_integer(unsigned(header_byte'(LENGTHS(i)))));
    end loop;
    if PORTS > 1 then
      send(PORTS - 1, CREDITS);
      send(PORTS - 1, 1);
    end if;
    wait until rising_edge(clk);

    assert port0.get(FRAMES_IN) = 3 report "port 0 accepted " & integer'image(port0.get(FRAMES_IN))
      severity error;
    assert port0.get(FRAMES_DROPPED) = 2
      report "port 0 dropped " & integer'image(port0.get(FRAMES_DROPPED)) severity error;
    assert port0.get(BYTES_IN) = 60 severity error;
    if PORTS > 1 then
      totals := last_port.snapshot;
      assert totals(FRAMES_IN) = 1 and totals(FRAMES_DROPPED) = 1 severity error;
    end if;
    report "port 0 drop rate " & integer'image(ratio_percent(port0.get(FRAMES_DROPPED), 5)) & "%";

    drain <= '1';
    wait until rising_edge(clk);
    drain <= '0';
    port0.reset;
    send(0, 64);
    wait until rising_edge(clk);
    assert port0.get(FRAMES_IN) = 1 severity error;

    done <= true;
    finish;
  end process stimulus;
end architecture sim;
