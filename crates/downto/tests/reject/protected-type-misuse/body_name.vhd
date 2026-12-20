package fifo_model_pkg is
  type word_fifo is protected
    procedure push(word : natural);
    impure function pop return natural;
    impure function is_empty return boolean;
  end protected word_fifo;
end package fifo_model_pkg;

package body fifo_model_pkg is
  type word_fifo_t is protected body
    type store_t is array (0 to 15) of natural;
    variable store : store_t;
    variable rd, wr, fill : natural := 0;
    procedure push(word : natural) is
    begin
      store(wr) := word;
      wr := (wr + 1) mod 16;
      fill := fill + 1;
    end procedure;
    impure function pop return natural is
      variable word : natural;
    begin
      word := store(rd);
      rd := (rd + 1) mod 16;
      fill := fill - 1;
      return word;
    end function;
    impure function is_empty return boolean is
    begin
      return fill = 0;
    end function;
  end protected body;
end package body fifo_model_pkg;
