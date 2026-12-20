-- A protected type body in a nested package body with no protected type
-- declaration of its name in the package is reported at its name, and a
-- protected type declared in a package nested two deep with no body in the
-- nested package body is reported at the declaration (LRM 4.8, 5.6.3).
-- NVC 1.23.1 and GHDL 6.1.0 both reject each, analysed on its own.
-- RUN: not downto bind p.vhd 2>&1 | FileCheck %s
-- CHECK: p.vhd:278..280: error[DT0206]: no protected type qt is declared for this protected type body
-- CHECK-NEXT: p.vhd:420..422: error[DT0220]: protected type pt has no body
-- CHECK-NOT: error
-- FILE: p.vhd
package outer is
  package inner is
    type pt is protected
      procedure s;
    end protected;
  end package;
end package;
package body outer is
  package body inner is
    type pt is protected body
      procedure s is begin end procedure;
    end protected body;
    type qt is protected body
    end protected body;
  end package body;
end package body;
package deep is
  package m is
    package n is
      type pt is protected
        procedure s;
      end protected;
      procedure t;
    end package;
  end package;
end package;
package body deep is
  package body m is
    package body n is
      procedure t is begin end procedure;
    end package body;
  end package body;
end package body;
