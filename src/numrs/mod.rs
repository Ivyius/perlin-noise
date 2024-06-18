use crate::TABLE_SIZE;

//>>> np.linspace(0, 3, 5)
//array([0.  , 0.75, 1.5 , 2.25, 3.  ])
//
//https://en.wikipedia.org/wiki/Linear_interpolation
//
pub fn linspace(v0: f32,  v1: f32 , n: usize) -> Vec<f32> {
    let mut cords = Vec::with_capacity(n);
    for t in 0..n {
        let r = v0 + t as f32 * (v1 - v0) / (n as f32 - 1.0);
        cords.push(r);
    }

    cords
}

//[array([[0., 2., 4.],
//       [0., 2., 4.],
//       [0., 2., 4.]]), array([[0., 0., 0.],
//       [2., 2., 2.],
//       [4., 4., 4.]])]
//
pub fn meshgrid(x: &Vec<f32>, y: &Vec<f32>) -> (Vec<Vec<f32>>, Vec<Vec<f32>>) {
    let length = y.len();
    let mut v0 = Vec::with_capacity(length);
    let mut v1 = Vec::with_capacity(length);

    for i in x.iter() {
        let mut z = Vec::with_capacity(length);

        v0.push(x.clone());

        for _ in 0..length {
            z.push(*i);
        }

        v1.push(z);
    }

    (v0, v1)
}

//array([[0., 2., 4.],
//       [0., 2., 4.]])
//>>> stack([f, f]).flatten()
//array([0., 2., 4., 0., 2., 4.])
//
pub fn stack_and_flatten(a: [usize; TABLE_SIZE], b: [usize; TABLE_SIZE]) -> Vec<usize> {
    let mut stacked = vec![];

    // this is a shit way to handle this rofl
    stacked.extend(a);
    stacked.extend(b);

    stacked
}
