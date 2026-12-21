-- An interface object of mode linkage, a signal parameter and a variable
-- parameter of mode out or inout, of class variable by default or written,
-- have no default expression (LRM 4.2.2.1, 6.5.2).
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:39..42: error[DT0389]: an interface object of mode linkage cannot have a default expression (LRM 6.5.2)
-- CHECK-NEXT: t.vhd:110..113: error[DT0389]: a signal parameter cannot have a default expression (LRM 6.5.2)
-- CHECK-NEXT: t.vhd:179..180: error[DT0389]: a variable parameter of mode out or inout cannot have a default expression (LRM 6.5.2)
-- CHECK-NEXT: t.vhd:244..245: error[DT0389]: a variable parameter of mode out or inout cannot have a default expression (LRM 6.5.2)
-- CHECK-NEXT: t.vhd:300..301: error[DT0389]: a variable parameter of mode out or inout cannot have a default expression (LRM 6.5.2)
-- CHECK-NOT: error
-- FILE: t.vhd
entity e is
  port (l : linkage bit := '0');
end;
architecture a of e is
  procedure p1 (signal s : in bit := '0') is
  begin
  end;
  procedure p2 (variable v : inout integer := 0) is
  begin
  end;
  procedure p3 (variable v : out integer := 0) is
  begin
  end;
  procedure p4 (n : out integer := 0) is
  begin
  end;
begin
end;
