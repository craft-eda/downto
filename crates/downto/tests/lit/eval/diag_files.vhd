-- Errors of the file operations of an evaluated call (LRM 5.5.2, 16.4,
-- DT0451): READLINE when ENDFILE would be TRUE; READLINE of a file open
-- for writing, or closed by FILE_CLOSE; WRITELINE of a file open for
-- reading; ENDFILE of a file object that is not open; FILE_OPEN without a
-- STATUS parameter of a file object that is already open. The ok_
-- constants are the clean twins. GHDL 6.1.0 stops with an error for each
-- bad_ constant; NVC 1.23.1 does too, except for `bad_past_end`, which it
-- evaluates.
-- RUN: not downto eval --file data.txt=data.txt t.vhd 2>&1 | FileCheck %s
-- CHECK: work.c package t.vhd
-- CHECK-NEXT: work.c package body t.vhd
-- CHECK-NEXT: work.u package t.vhd
-- CHECK-NEXT:   constant work.u.ok_past_end = 3
-- CHECK-NEXT:   constant work.u.bad_past_end : error
-- CHECK-NEXT:   constant work.u.ok_read_written = 1
-- CHECK-NEXT:     effect: open "out.txt" for writing
-- CHECK-NEXT:   constant work.u.bad_read_written : error
-- CHECK-NEXT:     effect: open "out.txt" for writing
-- CHECK-NEXT:   constant work.u.ok_write_read = 1
-- CHECK-NEXT:   constant work.u.bad_write_read : error
-- CHECK-NEXT:   constant work.u.ok_closed_end = false
-- CHECK-NEXT:   constant work.u.bad_closed_end : error
-- CHECK-NEXT:   constant work.u.ok_twice = 1
-- CHECK-NEXT:   constant work.u.bad_twice : error
-- CHECK-NEXT:   constant work.u.ok_closed_read = 1
-- CHECK-NEXT:   constant work.u.bad_closed_read : error
-- CHECK-NEXT: t.vhd:1985..1996: error[DT0451]: READLINE reads past the end of file "data.txt", in the call of past_end
-- CHECK-NEXT: t.vhd:649..651: note: evaluation stopped here
-- CHECK-NEXT: t.vhd:2100..2118: error[DT0451]: READLINE reads file "out.txt", which is not open for reading, in the call of read_written
-- CHECK-NEXT: t.vhd:884..886: note: evaluation stopped here
-- CHECK-NEXT: t.vhd:2216..2232: error[DT0451]: WRITELINE writes file "data.txt", which is not open for writing, in the call of write_read
-- CHECK-NEXT: t.vhd:1118..1120: note: evaluation stopped here
-- CHECK-NEXT: t.vhd:2329..2346: error[DT0451]: ENDFILE of a file object, which is not open, in the call of closed_end
-- CHECK-NEXT: t.vhd:1357..1359: note: evaluation stopped here
-- CHECK-NEXT: t.vhd:2429..2440: error[DT0451]: FILE_OPEN of "data.txt" with a file object that is already open, in the call of twice
-- CHECK-NEXT: t.vhd:1532..1542: note: evaluation stopped here
-- CHECK-NEXT: t.vhd:2541..2558: error[DT0451]: READLINE reads file "data.txt", which is not open for reading, in the call of closed_read
-- CHECK-NEXT: t.vhd:1814..1816: note: evaluation stopped here
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
use std.textio.all;
package c is
  impure function past_end(n : natural) return integer;
  impure function read_written(read_it : boolean) return integer;
  impure function write_read(write_it : boolean) return integer;
  impure function closed_end(open_it : boolean) return boolean;
  impure function twice(again : boolean) return integer;
  impure function closed_read(close_it : boolean) return integer;
end package;
package body c is
  -- DATA.TXT holds three lines.
  impure function past_end(n : natural) return integer is
    file fi : text open read_mode is "data.txt";
    variable l : line;
  begin
    for i in 1 to n loop
      readline(fi, l);
    end loop;
    return n;
  end function;
  impure function read_written(read_it : boolean) return integer is
    file fo : text open write_mode is "out.txt";
    variable l : line;
  begin
    if read_it then
      readline(fo, l);
    end if;
    return 1;
  end function;
  impure function write_read(write_it : boolean) return integer is
    file fi : text open read_mode is "data.txt";
    variable l : line;
  begin
    if write_it then
      writeline(fi, l);
    end if;
    return 1;
  end function;
  impure function closed_end(open_it : boolean) return boolean is
    file fi : text;
  begin
    if open_it then
      file_open(fi, "data.txt", read_mode);
    end if;
    return endfile(fi);
  end function;
  impure function twice(again : boolean) return integer is
    file fi : text open read_mode is "data.txt";
  begin
    if again then
      file_open(fi, "data.txt", read_mode);
    end if;
    return 1;
  end function;
  impure function closed_read(close_it : boolean) return integer is
    file fi : text open read_mode is "data.txt";
    variable l : line;
  begin
    if close_it then
      file_close(fi);
    end if;
    readline(fi, l);
    return 1;
  end function;
end package body;
use work.c.all;
package u is
  constant ok_past_end : integer := past_end(3);
  constant bad_past_end : integer := past_end(4);
  constant ok_read_written : integer := read_written(false);
  constant bad_read_written : integer := read_written(true);
  constant ok_write_read : integer := write_read(false);
  constant bad_write_read : integer := write_read(true);
  constant ok_closed_end : boolean := closed_end(true);
  constant bad_closed_end : boolean := closed_end(false);
  constant ok_twice : integer := twice(false);
  constant bad_twice : integer := twice(true);
  constant ok_closed_read : integer := closed_read(false);
  constant bad_closed_read : integer := closed_read(true);
end package;
-- FILE: data.txt
3 4
10 20 30
last
