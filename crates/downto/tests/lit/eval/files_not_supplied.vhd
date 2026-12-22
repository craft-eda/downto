-- No file is supplied by default: a call that opens a file for reading
-- defers its constant (`file`) with no diagnostic (LRM 6.4.2.5), whether
-- by a file declaration or by FILE_OPEN, with or without a STATUS
-- parameter. Opening for writing needs no supplied file: the open and the
-- lines written are effects.
-- RUN: downto eval t.vhd | FileCheck %s
-- CHECK: work.f package t.vhd
-- CHECK-NEXT: work.f package body t.vhd
-- CHECK-NEXT: work.u package t.vhd
-- CHECK-NEXT:   constant work.u.c_first_line : deferred (file)
-- CHECK-NEXT:   constant work.u.c_opened : deferred (file)
-- CHECK-NEXT:   constant work.u.c_read_status : deferred (file)
-- CHECK-NEXT:   constant work.u.c_write_status = open_ok
-- CHECK-NEXT:     effect: open "data.txt" for writing
-- CHECK-NEXT:   constant work.u.c_written = 1
-- CHECK-NEXT:     effect: open "log.txt" for writing
-- CHECK-NEXT:     effect: line "done" to "log.txt"
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
use std.textio.all;
package f is
  impure function first_line(name : string) return string;
  impure function opened(name : string) return integer;
  impure function status(name : string; mode : file_open_kind) return file_open_status;
  impure function written return integer;
end package;
package body f is
  impure function first_line(name : string) return string is
    file fi : text open read_mode is name;
    variable l : line;
  begin
    readline(fi, l);
    return l.all;
  end function;
  impure function opened(name : string) return integer is
    file fi : text;
  begin
    file_open(fi, name, read_mode);
    return 1;
  end function;
  impure function status(name : string; mode : file_open_kind) return file_open_status is
    file fo : text;
    variable st : file_open_status;
  begin
    file_open(st, fo, name, mode);
    return st;
  end function;
  impure function written return integer is
    file fo : text open write_mode is "log.txt";
    variable l : line;
  begin
    write(l, string'("done"));
    writeline(fo, l);
    return 1;
  end function;
end package body;
use work.f.all;
package u is
  constant c_first_line : string := first_line("data.txt");
  constant c_opened : integer := opened("data.txt");
  constant c_read_status : file_open_status := status("data.txt", read_mode);
  constant c_write_status : file_open_status := status("data.txt", write_mode);
  constant c_written : integer := written;
end package;
