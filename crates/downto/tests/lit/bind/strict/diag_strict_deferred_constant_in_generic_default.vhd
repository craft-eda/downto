-- Under --strict, a name of a deferred constant in the default of a formal
-- generic, of a nested package or a generic subprogram, before the end of
-- the constant's full declaration is the deviation DT0915: LRM 4.8 admits
-- only the defaults of component generics and ports and of subprogram
-- parameters there. The parameter default and the names after the full
-- declaration are not reported.
-- RUN: not downto bind --strict t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:80..81: error[DT0915]: deferred constant b is named in the default of a formal generic before its full declaration; LRM 4.8 admits there only the defaults of component generics and ports and of subprogram parameters
-- CHECK: t.vhd:139..140: error[DT0915]: deferred constant b is named in the default of a formal generic before its full declaration; LRM 4.8 admits there only the defaults of component generics and ports and of subprogram parameters
-- CHECK-NOT: error
-- FILE: t.vhd
package p is
  constant b : integer;
  package n is
    generic (g : integer := b);
  end package n;
  procedure q generic (h : integer := b) parameter (x : integer := b);
end package;
package body p is
  constant b : integer := 4;
  procedure q generic (h : integer := b) parameter (x : integer := b) is
  begin
  end procedure;
end package body;
