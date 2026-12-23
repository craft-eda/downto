-- Under --strict an object alias whose name is a simple or selected name
-- of an object of an access type (a1, a3) or of a protected type (a2) is
-- DT0914, as read literally such a name is not a static name (LRM 8.1), and
-- the name of an object alias must be one (LRM 6.6.2 c). GHDL 6.1.0 and
-- NVC 1.23.1 accept each one. alias_of_access_or_protected_object.vhd runs
-- the same input in the default mode.
-- RUN: not downto types --strict t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:406..408: error[DT0914]: this alias names an object of a protected type, which downto accepts; read literally, LRM 8.1 makes such a name not static, and LRM 6.6.2 c requires the name of an object alias to be static
-- CHECK-NEXT: t.vhd:484..485: error[DT0914]: this alias names an object of an access type, which downto accepts; read literally, LRM 8.1 makes such a name not static, and LRM 6.6.2 c requires the name of an object alias to be static
-- CHECK-NEXT: t.vhd:503..506: error[DT0914]: this alias names an object of an access type, which downto accepts; read literally, LRM 8.1 makes such a name not static, and LRM 6.6.2 c requires the name of an object alias to be static
-- CHECK-NOT: error
-- FILE: t.vhd
package pk is
  type ab is access bit_vector;
  type rp is record p : ab; n : integer; end record;
  type pt is protected
    procedure inc;
  end protected;
end package;
package body pk is
  type pt is protected body
    procedure inc is
    begin
    end procedure;
  end protected body;
end package body;
use work.pk.all;
entity e is end;
architecture a of e is
  shared variable sv : pt;
  alias a2 is sv;
begin
  process
    variable p : ab;
    variable r : rp;
    alias a1 is p;
    alias a3 is r.p;
  begin
    wait;
  end process;
end;
