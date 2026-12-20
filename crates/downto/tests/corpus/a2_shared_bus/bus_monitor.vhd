library ieee;
use ieee.std_logic_1164.all;

entity bus_monitor is
  generic (
    WIDTH     : positive := 16;
    SETTLE    : delay_length := 4 ns;
    MAX_QUIET : delay_length := 200 ns
  );
  port (
    clk      : in std_ulogic;
    bus_addr : in std_logic_vector(WIDTH - 1 downto 0);
    ack      : in std_logic
  );

  function contended(v : std_logic_vector) return boolean is
  begin
    for i in v'range loop
      if v(i) = 'X' then
        return true;
      end if;
    end loop;
    return false;
  end function;
begin
  assert SETTLE < MAX_QUIET report "settle time exceeds watchdog" severity failure;

  postponed assert not (ack = '1' and contended(bus_addr))
    report bus_monitor'path_name & ": contention on address " & to_hstring(bus_addr)
    severity error;

  settle_check : process (clk) is
  begin
    if rising_edge(clk) and ack = '1' then
      assert bus_addr'stable(SETTLE) or bus_addr'delayed(SETTLE) = bus_addr
        report bus_monitor'instance_name & ": address changed inside settle window"
        severity warning;
    end if;
  end process settle_check;
end entity bus_monitor;

architecture counting of bus_monitor is
  signal transfers : natural := 0;
  signal last_ack  : std_logic;
begin
  last_ack <= ack'delayed(SETTLE);

  count : process (bus_addr'transaction) is
  begin
    transfers <= transfers + 1;
  end process count;

  watchdog : postponed process is
  begin
    wait on clk until rising_edge(clk) and transfers > 0;
    loop
      wait for MAX_QUIET;
      exit when ack'quiet(MAX_QUIET) and bus_addr'quiet(MAX_QUIET);
    end loop;
    report counting'path_name & " bus idle after " & integer'image(transfers) & " transfers";
    wait;
  end process watchdog;
end architecture counting;
