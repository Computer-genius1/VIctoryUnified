import SwiftUI
import SceneKit

/// A small, original, offline 3D city prototype used to validate iPad gameplay,
/// touch input, camera follow, and vehicle movement independently of Xbox emulation.
struct PlayableCityDemoView: View {
    @StateObject private var game = CityDemoController()

    var body: some View {
        ZStack {
            CitySceneView(controller: game)
                .ignoresSafeArea()

            VStack(spacing: 0) {
                HStack {
                    VStack(alignment: .leading, spacing: 3) {
                        Text("VICTORY CITY")
                            .font(.system(size: 13, weight: .black, design: .rounded))
                            .tracking(2)
                        Text(game.isDriving ? "VEHICLE · FREE ROAM" : "ON FOOT · FREE ROAM")
                            .font(.system(size: 10, weight: .bold, design: .monospaced))
                            .foregroundStyle(.white.opacity(0.65))
                    }
                    Spacer()
                    Text("PROTOTYPE")
                        .font(.system(size: 10, weight: .bold, design: .rounded))
                        .tracking(1)
                        .padding(.horizontal, 11)
                        .padding(.vertical, 7)
                        .background(.white.opacity(0.13), in: Capsule())
                }
                .foregroundStyle(.white)
                .padding(.horizontal, 20)
                .padding(.top, 12)

                Spacer()

                HStack(alignment: .bottom) {
                    VStack(spacing: 5) {
                        Text("MOVE")
                            .font(.system(size: 9, weight: .bold, design: .rounded))
                            .tracking(1.5)
                            .foregroundStyle(.white.opacity(0.7))
                        TouchJoystick { x, y in
                            game.move(horizontal: x, forward: y)
                        }
                    }

                    Spacer()

                    VStack(spacing: 10) {
                        Button {
                            game.toggleVehicle()
                        } label: {
                            Label(game.isDriving ? "EXIT" : "DRIVE", systemImage: game.isDriving ? "figure.walk" : "car.fill")
                                .font(.system(size: 12, weight: .heavy, design: .rounded))
                                .frame(width: 108, height: 46)
                                .background(.black.opacity(0.62), in: Capsule())
                                .overlay(Capsule().stroke(.white.opacity(0.28), lineWidth: 1))
                        }
                        Button {
                            game.reset()
                        } label: {
                            Image(systemName: "arrow.counterclockwise")
                                .font(.system(size: 15, weight: .bold))
                                .frame(width: 46, height: 42)
                                .background(.black.opacity(0.55), in: Capsule())
                                .overlay(Capsule().stroke(.white.opacity(0.25), lineWidth: 1))
                        }
                    }
                    .foregroundStyle(.white)
                }
                .padding(.horizontal, 24)
                .padding(.bottom, 26)
            }
        }
        .preferredColorScheme(.dark)
        .statusBarHidden()
        .toolbar(.hidden, for: .navigationBar)
    }
}

private struct CitySceneView: UIViewRepresentable {
    @ObservedObject var controller: CityDemoController

    func makeUIView(context: Context) -> SCNView {
        let view = SCNView()
        view.scene = controller.scene
        view.pointOfView = controller.camera
        view.backgroundColor = UIColor(red: 0.48, green: 0.69, blue: 0.82, alpha: 1)
        view.antialiasingMode = .multisampling4X
        view.isPlaying = true
        view.rendersContinuously = true
        view.preferredFramesPerSecond = 60
        view.autoenablesDefaultLighting = true
        view.allowsCameraControl = false
        return view
    }

    func updateUIView(_ uiView: SCNView, context: Context) {
        uiView.scene = controller.scene
        uiView.pointOfView = controller.camera
    }
}

@MainActor
private final class CityDemoController: ObservableObject {
    let scene = SCNScene()
    let camera = SCNNode()
    private let player = SCNNode()
    private let vehicle = SCNNode()
    private var isInVehicle = false
    @Published private(set) var isDriving = false

    private var activeActor: SCNNode { isInVehicle ? vehicle : player }

    init() {
        buildWorld()
        updateCamera()
    }

    func move(horizontal: CGFloat, forward: CGFloat) {
        let x = Float(horizontal) * (isInVehicle ? 0.20 : 0.11)
        let z = Float(forward) * (isInVehicle ? 0.20 : 0.11)
        activeActor.position.x += x
        activeActor.position.z += z
        if abs(x) + abs(z) > 0.001 {
            activeActor.eulerAngles.y = atan2(x, z)
        }
        updateCamera()
    }

    func toggleVehicle() {
        if isInVehicle {
            player.position = SCNVector3(vehicle.position.x + 1.8, 0, vehicle.position.z)
            isInVehicle = false
        } else {
            let dx = player.position.x - vehicle.position.x
            let dz = player.position.z - vehicle.position.z
            if dx * dx + dz * dz < 100 {
                isInVehicle = true
            }
        }
        isDriving = isInVehicle
        updateCamera()
    }

    func reset() {
        player.position = SCNVector3(0, 0, 4)
        vehicle.position = SCNVector3(3, 0, 1)
        isInVehicle = false
        isDriving = false
        updateCamera()
    }

    private func updateCamera() {
        let target = activeActor.position
        camera.position = SCNVector3(target.x, target.y + 7.5, target.z + 12)
        camera.look(at: SCNVector3(target.x, target.y + 0.8, target.z))
    }

    private func buildWorld() {
        scene.rootNode.addChildNode(camera)
        let cameraLens = SCNCamera()
        cameraLens.fieldOfView = 62
        camera.camera = cameraLens

        scene.background.contents = UIColor(red: 0.48, green: 0.69, blue: 0.82, alpha: 1)
        scene.lightingEnvironment.intensity = 0.8

        let sun = SCNNode()
        sun.light = SCNLight()
        sun.light?.type = .directional
        sun.light?.intensity = 950
        sun.eulerAngles = SCNVector3(-0.9, 0.5, 0)
        scene.rootNode.addChildNode(sun)

        let ground = SCNNode(geometry: SCNPlane(width: 180, height: 180))
        ground.eulerAngles.x = -.pi / 2
        ground.geometry?.firstMaterial?.diffuse.contents = UIColor(red: 0.20, green: 0.34, blue: 0.23, alpha: 1)
        ground.position.y = -0.08
        scene.rootNode.addChildNode(ground)

        // A simple cross-shaped road grid gives the prototype a navigable city block.
        addRoad(width: 13, length: 150, position: SCNVector3(0, 0, 0), alongZ: true)
        addRoad(width: 150, length: 13, position: SCNVector3(0, 0.01, 0), alongZ: false)
        for offset in stride(from: -60.0, through: 60.0, by: 15.0) {
            addRoadMark(position: SCNVector3(0, 0.025, Float(offset)), alongZ: true)
            addRoadMark(position: SCNVector3(Float(offset), 0.026, 0), alongZ: false)
        }

        let buildingColors: [UIColor] = [
            UIColor(red: 0.72, green: 0.69, blue: 0.61, alpha: 1),
            UIColor(red: 0.48, green: 0.57, blue: 0.63, alpha: 1),
            UIColor(red: 0.72, green: 0.49, blue: 0.35, alpha: 1),
            UIColor(red: 0.56, green: 0.61, blue: 0.48, alpha: 1)
        ]
        for row in -3...3 {
            for column in -3...3 where !(row == 0 || column == 0) {
                let height = Float(5 + ((row * row + column * column) % 5) * 2)
                let width: CGFloat = 7.0 + CGFloat((row + column + 8) % 3)
                let depth: CGFloat = 7.0 + CGFloat((row * 2 - column + 12) % 3)
                let building = SCNNode(geometry: SCNBox(width: width, height: CGFloat(height), length: depth, chamferRadius: 0.12))
                building.geometry?.firstMaterial?.diffuse.contents = buildingColors[abs(row + column) % buildingColors.count]
                building.position = SCNVector3(Float(column) * 19, height / 2, Float(row) * 19)
                scene.rootNode.addChildNode(building)
                addWindows(to: building, width: width, height: CGFloat(height), depth: depth)
            }
        }

        addTree(at: SCNVector3(-9, 0, 10))
        addTree(at: SCNVector3(10, 0, -9))
        addTree(at: SCNVector3(-10, 0, -10))
        addTree(at: SCNVector3(9, 0, 10))

        player.geometry = SCNCapsule(capRadius: 0.42, height: 1.8)
        player.geometry?.firstMaterial?.diffuse.contents = UIColor(red: 0.12, green: 0.45, blue: 0.92, alpha: 1)
        player.position = SCNVector3(0, 0.9, 4)
        scene.rootNode.addChildNode(player)

        vehicle.geometry = SCNBox(width: 1.9, height: 0.85, length: 3.4, chamferRadius: 0.22)
        vehicle.geometry?.firstMaterial?.diffuse.contents = UIColor(red: 0.78, green: 0.12, blue: 0.10, alpha: 1)
        vehicle.position = SCNVector3(3, 0.55, 1)
        let cabin = SCNNode(geometry: SCNBox(width: 1.45, height: 0.72, length: 1.65, chamferRadius: 0.18))
        cabin.geometry?.firstMaterial?.diffuse.contents = UIColor(red: 0.12, green: 0.20, blue: 0.24, alpha: 1)
        cabin.position = SCNVector3(0, 0.72, -0.1)
        vehicle.addChildNode(cabin)
        scene.rootNode.addChildNode(vehicle)
    }

    private func addRoad(width: CGFloat, length: CGFloat, position: SCNVector3, alongZ: Bool) {
        let plane = SCNPlane(width: alongZ ? width : length, height: alongZ ? length : width)
        plane.firstMaterial?.diffuse.contents = UIColor(white: 0.16, alpha: 1)
        let node = SCNNode(geometry: plane)
        node.eulerAngles.x = -.pi / 2
        node.position = position
        scene.rootNode.addChildNode(node)
    }

    private func addRoadMark(position: SCNVector3, alongZ: Bool) {
        let mark = SCNNode(geometry: SCNBox(width: alongZ ? 0.16 : 3.2, height: 0.025, length: alongZ ? 3.2 : 0.16, chamferRadius: 0))
        mark.geometry?.firstMaterial?.diffuse.contents = UIColor(red: 0.93, green: 0.82, blue: 0.42, alpha: 1)
        mark.position = position
        scene.rootNode.addChildNode(mark)
    }

    private func addTree(at position: SCNVector3) {
        let trunk = SCNNode(geometry: SCNCylinder(radius: 0.18, height: 1.8))
        trunk.geometry?.firstMaterial?.diffuse.contents = UIColor.brown
        trunk.position = SCNVector3(position.x, 0.9, position.z)
        scene.rootNode.addChildNode(trunk)
        let crown = SCNNode(geometry: SCNSphere(radius: 1.15))
        crown.geometry?.firstMaterial?.diffuse.contents = UIColor(red: 0.13, green: 0.39, blue: 0.19, alpha: 1)
        crown.position = SCNVector3(position.x, 2.25, position.z)
        scene.rootNode.addChildNode(crown)
    }

    private func addWindows(to building: SCNNode, width: CGFloat, height: CGFloat, depth: CGFloat) {
        let material = SCNMaterial()
        material.diffuse.contents = UIColor(red: 0.55, green: 0.78, blue: 0.83, alpha: 1)
        let windowWidth = max(0.35, min(0.65, width / 12))
        let windowHeight: CGFloat = 0.7
        let rows = max(1, Int(height / 2.2))
        let columns = max(1, Int(width / 1.8))
        for row in 0..<rows {
            for column in 0..<columns {
                let window = SCNNode(geometry: SCNPlane(width: windowWidth, height: windowHeight))
                window.geometry?.materials = [material]
                window.position = SCNVector3(
                    Float(-width / 2 + CGFloat(column + 1) * width / CGFloat(columns + 1)),
                    Float(-height / 2 + CGFloat(row + 1) * height / CGFloat(rows + 1)),
                    Float(depth / 2 + 0.012)
                )
                building.addChildNode(window)
            }
        }
    }
}

private struct TouchJoystick: View {
    let onMove: (CGFloat, CGFloat) -> Void
    @State private var knob = CGSize.zero

    var body: some View {
        ZStack {
            Circle()
                .fill(.black.opacity(0.42))
                .frame(width: 116, height: 116)
                .overlay(Circle().stroke(.white.opacity(0.28), lineWidth: 1))
            Circle()
                .fill(.white.opacity(0.88))
                .frame(width: 48, height: 48)
                .shadow(color: .black.opacity(0.25), radius: 5, y: 2)
                .offset(knob)
        }
        .frame(width: 116, height: 116)
        .contentShape(Circle())
        .gesture(
            DragGesture(minimumDistance: 0)
                .onChanged { value in
                    let limit: CGFloat = 34
                    let dx = value.translation.width
                    let dy = value.translation.height
                    let length = max(1, hypot(dx, dy))
                    let scale = min(1, limit / length)
                    knob = CGSize(width: dx * scale, height: dy * scale)
                    onMove(knob.width / limit, -knob.height / limit)
                }
                .onEnded { _ in
                    knob = .zero
                }
        )
        .accessibilityLabel("Movement joystick")
    }
}
