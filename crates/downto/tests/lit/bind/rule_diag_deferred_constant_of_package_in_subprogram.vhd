-- A package declared in a subprogram, with its body: a function nested
-- inside a function of that body names the deferred constant before its full
-- declaration (LRM 4.8). The constant belongs to a body two subprograms
-- around the name.
-- RUN: not downto bind t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:306..307: error[DT0222]: deferred constant b is named before the end of its full declaration, other than in a default of a component generic or port or of a subprogram parameter (LRM 4.8)
-- CHECK-NOT: error
-- FILE: t.vhd
entity top is
end entity;
architecture rtl of top is
  function f return integer is
    package n is
      constant b : integer;
      function g return integer;
    end package n;
    package body n is
      function g return integer is
        function h return integer is
        begin
          return b;
        end function;
      begin
        return h;
      end function;
      constant b : integer := 1;
    end package body n;
  begin
    return n.b;
  end function;
begin
end architecture;
