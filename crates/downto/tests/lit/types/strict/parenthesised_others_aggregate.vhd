-- By default, an array aggregate with others enclosed in parentheses is
-- accepted silently in the places of LRM 9.3.3.3 and typed as if the
-- parentheses were absent; --strict reports DT0906.
-- RUN: downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: variable work.p(body).f.v : work.p.word (base std.standard.bit_vector)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  subtype word is bit_vector(0 to 3);
  type grid is array (0 to 1, 0 to 1) of bit;
  constant c1 : word := ((others => '0'));
  constant c2 : word := (((others => '1')));
  constant c3 : word := word'(((others => '0')));
  function f (w : word) return word;
  attribute tag : word;
  attribute tag of f : function is ((others => '1'));
end;
package body p is
  function f (w : word) return word is
    variable v : word;
  begin
    v := ((others => '1'));
    v := f(((others => '0')));
    return ((others => '0'));
  end;
end;
use work.p.all;
entity e is
  generic (gw : word := ((others => '0')));
  port (pw : in word := ((others => '0')));
end;
architecture a of e is
  signal s : word := ((others => '0'));
begin
  s <= ((others => '1'));
  process
    variable c : word;
  begin
    case c is
      when ((others => '0')) => null;
      when others => null;
    end case;
    wait;
  end process;
end;
