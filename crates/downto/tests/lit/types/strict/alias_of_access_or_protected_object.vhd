-- By default an object alias whose name is a simple or selected name of
-- an object of an access or a protected type is accepted (DT0914 of the
-- strict mode table; LRM 6.6.2 c, 8.1).
-- RUN: downto types t.vhd 2>&1 | FileCheck %s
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
