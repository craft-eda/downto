package log_types is
  type entry;
  type entry_ptr is access entry;
  type entry is record
    stamp : natural;
    code  : natural;
    older : entry_ptr;
  end record;
  type entry_file is file of entry_ptr;
end package log_types;

use work.log_types.all;

entity event_log is
end entity event_log;

architecture sim of event_log is
begin
  collect : process is
    variable newest : entry_ptr;
  begin
    for i in 1 to 3 loop
      newest := new entry'(stamp => i * 10, code => i, older => newest);
    end loop;
    report "latest code " & integer'image(newest.code);
    wait;
  end process collect;
end architecture sim;
