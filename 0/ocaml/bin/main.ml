let rec grad_iterator acc grad step iter =
  match iter with
  | 0 -> acc
  | _ ->
      grad_iterator
        (acc +. (grad *. step))
        (grad -. (acc *. step))
        step (iter - 1)

let () = Callback.register "ml_grad_iterator" grad_iterator
