library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

package trace_types is
  type access_kind is (read, write, idle);

  type bus_event is record
    stamp : time;
    kind  : access_kind;
    addr  : natural;
    data  : std_ulogic_vector(15 downto 0);
  end record bus_event;

  function event_image(e : bus_event) return string;
  function int_image(i : integer) return string;
end package trace_types;

package body trace_types is
  function event_image(e : bus_event) return string is
  begin
    return time'image(e.stamp) & " " & access_kind'image(e.kind) & " @" & integer'image(e.addr)
      & " = " & to_hstring(e.data);
  end function;

  function int_image(i : integer) return string is
  begin
    return integer'image(i);
  end function;
end package body trace_types;

library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use std.textio.all;
library trace_lib;
use work.trace_types.all;

entity bus_tracer is
  generic (DEPTH : positive := 8; LOG_NAME : string := "bus_trace.log");
  port (
    clk   : in std_ulogic;
    valid : in std_ulogic;
    wr    : in std_ulogic;
    addr  : in unsigned(7 downto 0);
    data  : in std_ulogic_vector(15 downto 0);
    flush : in std_ulogic
  );
end entity bus_tracer;

architecture model of bus_tracer is
  package event_trace is new trace_lib.trace_buffer_pkg
    generic map (entry_t => bus_event, DEPTH => DEPTH, image => event_image);
  package gap_trace is new trace_lib.trace_buffer_pkg
    generic map (entry_t => integer, DEPTH => 4, image => int_image);

  shared variable events : event_trace.trace_buffer;
  shared variable gaps   : gap_trace.trace_buffer;
  constant TAG : string := bus_tracer'path_name;
  signal recorded : natural := 0;
  signal pending  : natural := 0;
begin
  capture : process (clk) is
    variable idle_cycles : natural := 0;
    variable kind        : access_kind;
  begin
    if rising_edge(clk) then
      if ?? valid then
        kind := read when wr = '0' else access_kind'rightof(read);
        events.push((stamp => now, kind => kind, addr => to_integer(addr), data => data));
        if idle_cycles > 0 then
          gaps.push(idle_cycles);
        end if;
        idle_cycles := 0;
        recorded <= recorded + 1;
        pending  <= events.count;
      else
        idle_cycles := idle_cycles + 1;
      end if;
    end if;
  end process capture;

  report_log : process is
    file log : text;
  begin
    wait until flush = '1';
    file_open(log, LOG_NAME, write_mode);
    event_trace.dump(events, log, TAG);
    gap_trace.dump(gaps, log, capture'instance_name);
    file_close(log);
  end process report_log;
end architecture model;
