-- With `--file data.txt=data.txt`, the host supplies DATA.TXT to the
-- evaluation, and a call that reads it is evaluated (LRM 6.4.2.5, 5.5.2,
-- 16.4). A file declaration with open information opens the file, and so
-- does FILE_OPEN; ENDFILE is TRUE once no line is left; READLINE returns
-- the next line without its end, and the last line need not end with LF.
-- FILE_OPEN with a STATUS parameter gives OPEN_OK, and STATUS_ERROR for a
-- file object that is already open. A file opened for writing or appending
-- is an effect, as is each line written to it; lines written in one
-- evaluation are read back from the file (`round_trip`), and nothing is
-- written to the real file system. Opening for reading a name the host did
-- not supply defers the constant (`file`) with no diagnostic. NVC 1.23.1
-- and GHDL 6.1.0, run beside the same DATA.TXT, give the same values.
-- RUN: downto eval --file data.txt=data.txt t.vhd | FileCheck %s
-- CHECK: work.f package t.vhd
-- CHECK-NEXT: work.f package body t.vhd
-- CHECK-NEXT: work.u package t.vhd
-- CHECK-NEXT:   constant work.u.c_total = 67
-- CHECK-NEXT:   constant work.u.c_lines = 3
-- CHECK-NEXT:   constant work.u.c_read_status = open_ok
-- CHECK-NEXT:   constant work.u.c_write_status = open_ok
-- CHECK-NEXT:     effect: open "out.txt" for writing
-- CHECK-NEXT:   constant work.u.c_append_status = open_ok
-- CHECK-NEXT:     effect: open "out.txt" for appending
-- CHECK-NEXT:   constant work.u.c_round_trip = "third" (1 to 5)
-- CHECK-NEXT:     effect: open "scratch.txt" for writing
-- CHECK-NEXT:     effect: line "first" to "scratch.txt"
-- CHECK-NEXT:     effect: line "second" to "scratch.txt"
-- CHECK-NEXT:     effect: open "scratch.txt" for appending
-- CHECK-NEXT:     effect: line "third" to "scratch.txt"
-- CHECK-NEXT:   constant work.u.c_last_line = "last" (1 to 4)
-- CHECK-NEXT:   constant work.u.c_reopened = status_error
-- CHECK-NEXT:   constant work.u.c_missing : deferred (file)
-- CHECK-NEXT:   constant work.u.c_missing_status : deferred (file)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
use std.textio.all;
package f is
  impure function total(name : string) return integer;
  impure function count_lines(name : string) return integer;
  impure function status(name : string; mode : file_open_kind) return file_open_status;
  impure function round_trip return string;
  impure function last_line return string;
  impure function reopened return file_open_status;
end package;
package body f is
  -- READLINE returns each line without its end; READ with GOOD reads the
  -- integers of each line.
  impure function total(name : string) return integer is
    file fi : text open read_mode is name;
    variable l : line;
    variable n, s : integer := 0;
    variable ok : boolean;
  begin
    while not endfile(fi) loop
      readline(fi, l);
      loop
        read(l, n, ok);
        exit when not ok;
        s := s + n;
      end loop;
    end loop;
    return s;
  end function;
  impure function count_lines(name : string) return integer is
    file fi : text;
    variable l : line;
    variable c : integer := 0;
  begin
    file_open(fi, name, read_mode);
    while not endfile(fi) loop
      readline(fi, l);
      c := c + 1;
    end loop;
    file_close(fi);
    return c;
  end function;
  -- FILE_OPEN with a STATUS parameter: a supplied file opens for reading,
  -- and any name opens for writing or appending.
  impure function status(name : string; mode : file_open_kind) return file_open_status is
    file fo : text;
    variable st : file_open_status;
  begin
    file_open(st, fo, name, mode);
    return st;
  end function;
  -- Lines written to a file in one evaluation are read back from it.
  impure function round_trip return string is
    file fo : text;
    variable l : line;
  begin
    file_open(fo, "scratch.txt", write_mode);
    write(l, string'("first"));
    writeline(fo, l);
    write(l, string'("second"));
    writeline(fo, l);
    file_close(fo);
    file_open(fo, "scratch.txt", append_mode);
    write(l, string'("third"));
    writeline(fo, l);
    file_close(fo);
    file_open(fo, "scratch.txt", read_mode);
    readline(fo, l);
    readline(fo, l);
    readline(fo, l);
    return l.all;
  end function;
  -- The last line of a file need not end with LF.
  impure function last_line return string is
    file fi : text open read_mode is "data.txt";
    variable l : line;
  begin
    readline(fi, l);
    readline(fi, l);
    readline(fi, l);
    return l.all;
  end function;
  -- Opening a file that is open gives STATUS_ERROR and leaves it open.
  impure function reopened return file_open_status is
    file fi : text open read_mode is "data.txt";
    variable st : file_open_status;
    variable l : line;
  begin
    file_open(st, fi, "data.txt", read_mode);
    readline(fi, l);
    return st;
  end function;
end package body;
use work.f.all;
package u is
  constant c_total : integer := total("data.txt");
  constant c_lines : integer := count_lines("data.txt");
  constant c_read_status : file_open_status := status("data.txt", read_mode);
  constant c_write_status : file_open_status := status("out.txt", write_mode);
  constant c_append_status : file_open_status := status("out.txt", append_mode);
  constant c_round_trip : string := round_trip;
  constant c_last_line : string := last_line;
  constant c_reopened : file_open_status := reopened;
  -- Not supplied by the host: the evaluation defers, with no diagnostic.
  constant c_missing : integer := total("missing.txt");
  constant c_missing_status : file_open_status := status("missing.txt", read_mode);
end package;
-- FILE: data.txt
3 4
10 20 30
last
