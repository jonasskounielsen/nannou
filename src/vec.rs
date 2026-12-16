#[derive(Clone, Copy, Debug)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vec3 {
    pub const UP:    Self = Vec3 { x:  0.0, y:  1.0, z:  0.0};
    pub const DOWN:  Self = Vec3 { x:  0.0, y: -1.0, z:  0.0};
    pub const LEFT:  Self = Vec3 { x: -1.0, y:  0.0, z:  0.0};
    pub const RIGHT: Self = Vec3 { x:  1.0, y:  0.0, z:  0.0};
    pub const IN:    Self = Vec3 { x:  0.0, y:  0.0, z:  1.0};
    pub const OUT:   Self = Vec3 { x:  0.0, y:  0.0, z: -1.0};
    
    pub fn new((x, y, z): (f32, f32, f32)) -> Self {
        Self { x, y, z, }
    }

    pub fn mag(&self) -> f32 {
        (self.x.powi(2) + self.y.powi(2) + self.z.powi(2)).sqrt()
    }

    pub fn scale(&self, new_mag: f32) -> Vec3 {
        if self.mag() == 0.0 {
            panic!("vector has no direction");
        }
        *self * (new_mag / self.mag())
    }

    pub fn scale_or(&self, new_mag: f32, fallback_direction: Vec3) -> Vec3 {
        if self.mag() == 0.0 {
            fallback_direction
        } else {
            *self
        }.scale(new_mag)
    }

    pub fn norm(&self) -> Vec3 {
        self.scale(1.0)
    }

    // pub fn slope(&self) -> f32 {
    //     if self.x == 0.0 {
    //         panic!("slope is infinite");
    //     }
    //     self.y / self.x
    // }

    pub fn dist(&self, other: Vec3) -> f32 {
        (*self - other).mag()
    }

    pub fn dot(&self, other: Vec3) -> f32 {
        self.x * other.x + self.y * other.y + self.z * other.z
    }

    pub fn comp(&self, along: Vec3) -> f32 {
        self.dot(along) / along.mag()
    }

    pub fn proj(&self, along: Vec3) -> Vec3 {
        self.dot(along) / along.dot(along) * along
    }

    pub fn reflect(&self, about: Vec3) -> Vec3 {
        *self - about * (self.dot(about)) * 2.0
    }

    pub fn inv(&self) -> Vec3 {
        *self * -1.0
    }

    // pub fn perp(&self) -> Vec3 {
    //     Vec3 {
    //         x: -self.y,
    //         y:  self.x,
    //     }
    // }
}

impl std::ops::Mul<f32> for Vec3 {
    type Output = Vec3;
    
    fn mul(self, rhs: f32) -> Self::Output {
        Vec3 {
            x: self.x * rhs,
            y: self.y * rhs,
            z: self.z * rhs,
        }
    }
}

impl std::ops::Mul<Vec3> for f32 {
    type Output = Vec3;
    
    fn mul(self, rhs: Vec3) -> Self::Output {
        rhs * self
    }
}

impl std::ops::Div<f32> for Vec3 {
    type Output = Vec3;
    
    fn div(self, rhs: f32) -> Self::Output {
        Vec3 {
            x: self.x / rhs,
            y: self.y / rhs,
            z: self.z / rhs,
        }
    }
}

impl std::ops::Add<Vec3> for Vec3 {
    type Output = Vec3;
    
    fn add(self, rhs: Vec3) -> Self::Output {
        Vec3 {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
            z: self.z + rhs.z
        }
    }
}

impl std::ops::AddAssign for Vec3 {
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}

impl std::ops::Sub for Vec3 {
    type Output = Vec3;

    fn sub(self, rhs: Self) -> Self::Output {
        Vec3 {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
            z: self.z - rhs.z
        }
    }
}
