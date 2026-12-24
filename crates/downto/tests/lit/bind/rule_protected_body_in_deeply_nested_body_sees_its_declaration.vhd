-- A protected type body in a package body two levels inside a library
-- package body completes the declaration in the innermost package, and sees
-- its methods before their bodies (LRM 5.6.3, 12.1).
-- RUN: downto bind t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- FILE: t.vhd
package p is
  package o is
    package n is
      type pt is protected
        procedure second;
        procedure first;
      end protected pt;
    end package n;
  end package o;
end package p;
package body p is
  package body o is
    package body n is
      type pt is protected body
        procedure second is
        begin
          first;
        end procedure;
        procedure first is
        begin
        end procedure;
      end protected body pt;
    end package body n;
  end package body o;
end package body p;
