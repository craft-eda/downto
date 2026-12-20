package score_pkg is
  type scoreboard is protected
    procedure expect(value : integer);
    procedure check(value : integer);
    impure function errors return natural;
  end protected scoreboard;

  procedure summarize(board : in scoreboard; name : string);
end package score_pkg;

package body score_pkg is
  type scoreboard is protected body
    variable expected : integer := 0;
    variable mismatches : natural := 0;
    procedure expect(value : integer) is
    begin
      expected := value;
    end procedure;
    procedure check(value : integer) is
    begin
      if value /= expected then
        mismatches := mismatches + 1;
      end if;
    end procedure;
    impure function errors return natural is
    begin
      return mismatches;
    end function;
  end protected body scoreboard;

  procedure summarize(variable board : inout scoreboard; name : string) is
  begin
    report name & ": " & integer'image(board.errors) & " mismatches";
  end procedure;
end package body score_pkg;
