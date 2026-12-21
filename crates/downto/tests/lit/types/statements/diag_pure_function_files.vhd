-- A pure function references no explicitly declared file object, its own
-- included; a file parameter is an interface object, not one (LRM 4.3,
-- 6.4.2.1). NVC 1.23.1 and GHDL 6.1.0 reject the declaration of the file
-- in the function; GHDL 6.1.0 accepts the reference to the outer file.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:211..213: error[DT0342]: fh is a file: a pure function cannot reference an explicitly declared file object (LRM 4.3)
-- CHECK-NEXT: t.vhd:308..316: error[DT0342]: log_file is a file: a pure function cannot reference an explicitly declared file object (LRM 4.3)
-- CHECK-NOT: error
-- FILE: t.vhd
use std.textio.all;
entity e is
end;
architecture a of e is
  file log_file : text;
  function f1 return integer is
    file fh : text open read_mode is "values.txt";
    variable l : line;
  begin
    readline(fh, l);
    return 0;
  end function;
  function f2 return boolean is
  begin
    return endfile(log_file);
  end function;
  function f3 (file fp : text) return boolean is
  begin
    return endfile(fp);
  end function;
begin
end;
