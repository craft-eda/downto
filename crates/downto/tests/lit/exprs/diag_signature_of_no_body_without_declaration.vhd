-- A signature that no overload has is still an error where a body without a
-- declaration has the parameter names of another overload (LRM 4.5.3). A body
-- whose marks are spelled otherwise and denote the types of its declaration does
-- not conform to it (LRM 4.10): that is one error, and calls are not ambiguous.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:{{[0-9.]+}}: error[DT0330]: no visible subprogram or enumeration literal f matches the signature
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0313]: no visible subprogram or literal f matches the signature
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0221]: the body of n does not conform to its declaration
-- CHECK-NOT: error
-- FILE: t.vhd
entity e is
end entity;
architecture a of e is
  function f (x : bit) return integer;
  function f (x : integer) return integer is begin return 2; end function;
  function f (x : bit) return integer is begin return 1; end function;
  attribute note : string;
  attribute note of f [integer return integer] : function is "x";
  constant c : string := f [real return integer]'note;
  alias g is f [real return integer];
  function n (x : integer) return integer;
  function n (x : natural) return integer is begin return 1; end function;
  constant v : integer := n(1);
begin
end architecture;
