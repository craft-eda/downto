package tally_pkg is
  type tally is protected
    procedure add;
    impure function total return natural;
  end protected tally;
end package tally_pkg;

package body tally_pkg is
  type tally is protected body
    variable passed : natural := 0;
    procedure add is
    begin
      passed := passed + 1;
    end procedure;
    impure function total return natural is
    begin
      return passed;
    end function;
  end protected body;

  type tally is protected body variable failed : natural := 0; procedure add is begin end; impure function total return natural is begin return failed; end; end protected body;

  shared variable checks : tally;
end package body tally_pkg;
