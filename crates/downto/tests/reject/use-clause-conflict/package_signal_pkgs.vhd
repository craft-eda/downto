package board_signals is
  signal sys_reset : bit := '1';
  signal heartbeat : bit := '0';
end package board_signals;

package debug_signals is
  signal sys_reset : bit := '0';
  signal trace_on  : bit := '0';
end package debug_signals;
