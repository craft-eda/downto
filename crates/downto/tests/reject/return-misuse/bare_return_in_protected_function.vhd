package fifo_model_pkg is
  type fifo_model is protected
    procedure push(v : natural);
    impure function pop return natural;
    impure function empty return boolean;
  end protected fifo_model;
end package fifo_model_pkg;

package body fifo_model_pkg is
  type fifo_model is protected body
    type store_t is array (0 to 31) of natural;
    variable store      : store_t;
    variable head, tail : natural range 0 to 31 := 0;
    variable used       : natural range 0 to 32 := 0;

    procedure push(v : natural) is
    begin
      store(tail) := v;
      tail := (tail + 1) mod 32;
      used := used + 1;
    end procedure;

    impure function pop return natural is
      variable v : natural;
    begin
      if used = 0 then
        return;
      end if;
      v := store(head);
      head := (head + 1) mod 32;
      used := used - 1;
      return v;
    end function;

    impure function empty return boolean is
    begin
      return used = 0;
    end function;
  end protected body fifo_model;
end package body fifo_model_pkg;
