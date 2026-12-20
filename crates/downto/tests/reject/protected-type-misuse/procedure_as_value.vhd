package txn_pkg is
  type txn_log is protected
    procedure record_txn(addr : natural);
    procedure flush;
    impure function pending return natural;
  end protected txn_log;
end package txn_pkg;

package body txn_pkg is
  type txn_log is protected body
    variable count : natural := 0;
    procedure record_txn(addr : natural) is
    begin
      count := count + 1;
    end procedure;
    procedure flush is
    begin
      count := 0;
    end procedure;
    impure function pending return natural is
    begin
      return count;
    end function;
  end protected body txn_log;
end package body txn_pkg;

use work.txn_pkg.all;

entity bus_recorder is
  port (strobe : in bit; addr : in natural);
end entity bus_recorder;

architecture sim of bus_recorder is
  shared variable log : txn_log;
begin
  capture : process (strobe) is
    variable backlog : natural;
  begin
    if strobe = '1' then
      log.record_txn(addr);
      backlog := log.flush;
      if backlog > 64 then
        log.flush;
      end if;
    end if;
  end process capture;
end architecture sim;
