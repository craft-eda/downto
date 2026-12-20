use std.textio.all;

package bus_log is
  file trace_file : text open write_mode is "bus_trace.log";
  function describe(code : natural) return string;
  procedure log_error(code : natural);
end package bus_log;

package body bus_log is
  function describe(code : natural) return string is
    variable text : line;
  begin
    writeline(trace_file, text);
    case code is
      when 0 => return "okay";
      when 1 => return "slave error";
      when 2 => return "decode error";
      when others => return "unknown";
    end case;
  end function;

  procedure log_error(code : natural) is
    variable l : line;
  begin
    write(l, describe(code));
    writeline(trace_file, l);
  end procedure;
end package body bus_log;
