-- A package body nested in a package body completes the package declared
-- in the enclosing package, at any depth of nesting (LRM 4.8), and a
-- protected type body in it completes the protected type declared in that
-- package (LRM 5.6.3). The same holds for nested packages in a package
-- body, an architecture and a block, for a generic package, and for a
-- protected type declared in a subprogram.
-- NVC 1.23.1 and GHDL 6.1.0 both analyse this design.
-- RUN: downto bind p.vhd 2>&1 | FileCheck %s
-- CHECK: work.deep package body p.vhd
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
  end package body;
end package body;
package pb is
end package;
package body pb is
  package inner is
    type pt is protected
      procedure s;
    end protected;
  end package;
  package body inner is
    type pt is protected body
      procedure s is begin end procedure;
    end protected body;
  end package body;
end package body;
package deep is
  package m is
    package n is
      type pt is protected
        procedure s;
      end protected;
    end package;
  end package;
end package;
package body deep is
  package body m is
    package body n is
      type pt is protected body
        procedure s is begin end procedure;
      end protected body;
    end package body;
  end package body;
end package body;
package gen is
  generic (w : natural);
  type pt is protected
    procedure s;
  end protected;
end package;
package body gen is
  type pt is protected body
    procedure s is begin end procedure;
  end protected body;
end package body;
package inst is new work.gen generic map (w => 1);
entity e is
end entity;
architecture a of e is
  package inner is
    type pt is protected
      procedure s;
    end protected;
  end package;
  package body inner is
    type pt is protected body
      procedure s is begin end procedure;
    end protected body;
  end package body;
  procedure q is
    type qt is protected
      procedure s;
    end protected;
    type qt is protected body
      procedure s is begin end procedure;
    end protected body;
  begin
  end procedure;
begin
  b : block is
    package inner is
      type pt is protected
        procedure s;
      end protected;
    end package;
    package body inner is
      type pt is protected body
        procedure s is begin end procedure;
      end protected body;
    end package body;
  begin
  end block;
end architecture;
