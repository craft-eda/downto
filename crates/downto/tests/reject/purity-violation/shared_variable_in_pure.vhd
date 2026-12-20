package credit_pkg is
  type credit_counter is protected
    procedure take(n : natural);
    impure function available return natural;
  end protected credit_counter;

  function can_send(len, limit : natural) return boolean;
  function budget(limit : natural) return natural;
end package credit_pkg;

package body credit_pkg is
  type credit_counter is protected body
    variable count : natural := 64;
    procedure take(n : natural) is
    begin
      count := count - n;
    end procedure;
    impure function available return natural is
    begin
      return count;
    end function;
  end protected body credit_counter;

  shared variable credits : credit_counter;

  function budget(limit : natural) return natural is
  begin
    return credits.available;
  end function;

  function can_send(len, limit : natural) return boolean is
  begin
    return len <= budget(limit);
  end function;
end package body credit_pkg;
