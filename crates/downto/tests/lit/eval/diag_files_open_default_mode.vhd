-- FILE_OPEN without an Open_Kind actual opens the file for reading, in both
-- forms, by position, by name and through an alias of the operation, as
-- Open_Kind defaults to READ_MODE (LRM 5.5.2). So a WRITELINE after it is
-- an error (DT0451).
-- RUN: not downto eval --file data.txt=data.txt t.vhd 2>&1 | FileCheck %s
-- CHECK: work.f package t.vhd
-- CHECK-NEXT: work.f package body t.vhd
-- CHECK-NEXT: work.u package t.vhd
-- CHECK-NEXT:   constant work.u.c_first = "first" (1 to 5)
-- CHECK-NEXT:   constant work.u.c_status = open_ok
-- CHECK-NEXT:   constant work.u.c_alias = "second" (1 to 6)
-- CHECK-NEXT:   constant work.u.c_write : error
-- CHECK-NEXT: t.vhd:1342..1353: error[DT0451]: WRITELINE writes file "data.txt", which is not open for writing, in the call of write_after
-- CHECK-NEXT: t.vhd:1082..1084: note: evaluation stopped here
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
use std.textio.all;
package f is
  impure function first_line return string;
  impure function first_status return file_open_status;
  impure function by_alias return string;
  impure function write_after return boolean;
end package;
package body f is
  alias open_text is file_open [text, string, file_open_kind];
  impure function first_line return string is
    file fi : text;
    variable l : line;
  begin
    file_open(fi, "data.txt");
    readline(fi, l);
    return l.all;
  end function;
  impure function first_status return file_open_status is
    file fi : text;
    variable st : file_open_status;
  begin
    file_open(st, fi, "data.txt");
    return st;
  end function;
  impure function by_alias return string is
    file fi : text;
    variable l : line;
  begin
    open_text(fi, "data.txt");
    readline(fi, l);
    readline(fi, l);
    return l.all;
  end function;
  impure function write_after return boolean is
    file fi : text;
    variable l : line;
  begin
    file_open(external_name => "data.txt", f => fi);
    write(l, string'("x"));
    writeline(fi, l);
    return true;
  end function;
end package body;
use work.f.all;
package u is
  constant c_first : string := first_line;
  constant c_status : file_open_status := first_status;
  constant c_alias : string := by_alias;
  constant c_write : boolean := write_after;
end package;
-- FILE: data.txt
first
second
