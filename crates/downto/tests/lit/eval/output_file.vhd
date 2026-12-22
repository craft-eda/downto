-- OUTPUT and INPUT of TEXTIO are opened by elaboration of the design, not
-- by an evaluated call (LRM 16.4, 14.4.2.5): FILE_CLOSE or FILE_OPEN of
-- either, with or without a STATUS parameter, defers the constant (`file`)
-- with no diagnostic, so no write to OUTPUT after its FILE_CLOSE
-- succeeds (5.5.2). The ok_ constants are the twins that leave OUTPUT
-- open.
-- RUN: downto eval t.vhd | FileCheck %s
-- CHECK: work.o package t.vhd
-- CHECK-NEXT: work.o package body t.vhd
-- CHECK-NEXT: work.u package t.vhd
-- CHECK-NEXT:   constant work.u.ok_closed = 1
-- CHECK-NEXT:     effect: line "after" to "STD_OUTPUT"
-- CHECK-NEXT:   constant work.u.bad_closed : deferred (file)
-- CHECK-NEXT:   constant work.u.ok_reopened = 1
-- CHECK-NEXT:   constant work.u.bad_reopened : deferred (file)
-- CHECK-NEXT:   constant work.u.ok_status = open_ok
-- CHECK-NEXT:   constant work.u.bad_status : deferred (file)
-- CHECK-NEXT:   constant work.u.ok_input = 1
-- CHECK-NEXT:   constant work.u.bad_input : deferred (file)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
use std.textio.all;
package o is
  impure function closed(close_it : boolean) return integer;
  impure function reopened(open_it : boolean) return integer;
  impure function status_of(open_it : boolean) return file_open_status;
  impure function input_closed(close_it : boolean) return integer;
end package;
package body o is
  -- OUTPUT is opened by the design's elaboration; closing it leaves the
  -- rest to elaboration.
  impure function closed(close_it : boolean) return integer is
    variable l : line;
  begin
    if close_it then
      file_close(output);
    end if;
    write(l, string'("after"));
    writeline(output, l);
    return 1;
  end function;
  impure function reopened(open_it : boolean) return integer is
  begin
    if open_it then
      file_open(output, "other.txt", write_mode);
    end if;
    return 1;
  end function;
  impure function status_of(open_it : boolean) return file_open_status is
    variable st : file_open_status := open_ok;
  begin
    if open_it then
      file_open(st, output, "other.txt", write_mode);
    end if;
    return st;
  end function;
  impure function input_closed(close_it : boolean) return integer is
  begin
    if close_it then
      file_close(input);
    end if;
    return 1;
  end function;
end package body;
use work.o.all;
package u is
  constant ok_closed : integer := closed(false);
  constant bad_closed : integer := closed(true);
  constant ok_reopened : integer := reopened(false);
  constant bad_reopened : integer := reopened(true);
  constant ok_status : file_open_status := status_of(false);
  constant bad_status : file_open_status := status_of(true);
  constant ok_input : integer := input_closed(false);
  constant bad_input : integer := input_closed(true);
end package;
