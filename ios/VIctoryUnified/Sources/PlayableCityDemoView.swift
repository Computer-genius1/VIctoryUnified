import SwiftUI
import SceneKit

/// Original open-world story prototype. This is an iPad-native game slice,
/// not an Xbox title emulator or a recreation of any commercial game's assets.
struct PlayableCityDemoView: View {
    @StateObject private var game = CityDemoController()

    var body: some View {
        ZStack {
            CitySceneView(controller: game).ignoresSafeArea()

            VStack(spacing: 0) {
                HStack(alignment: .top) {
                    VStack(alignment: .leading, spacing: 4) {
                        Text("PORT AURORA")
                            .font(.system(size: 17, weight: .black, design: .rounded))
                            .tracking(2.2)
                        Text("SOUTH COAST  ·  18:42")
                            .font(.system(size: 10, weight: .bold, design: .monospaced))
                            .foregroundStyle(.white.opacity(0.72))
                    }
                    Spacer()
                    VStack(alignment: .trailing, spacing: 7) {
                        Text("STORY MODE")
                            .font(.system(size: 10, weight: .heavy, design: .rounded))
                            .tracking(1.6)
                        Text(game.isDriving ? "IN VEHICLE" : "ON FOOT")
                            .font(.system(size: 10, weight: .bold, design: .monospaced))
                            .foregroundStyle(.white.opacity(0.72))
                        RadarMapView(player: game.radarPlayer, target: game.radarTarget)
                            .frame(width: 104, height: 104)
                    }
                }
                .foregroundStyle(.white)
                .padding(.horizontal, 22)
                .padding(.top, 14)

                HStack(alignment: .top, spacing: 10) {
                    VStack(alignment: .leading, spacing: 5) {
                        Text(game.missionTitle.uppercased())
                            .font(.system(size: 10, weight: .black, design: .rounded))
                            .tracking(1.3)
                            .foregroundStyle(Color(red: 0.98, green: 0.76, blue: 0.35))
                        Text(game.objective)
                            .font(.system(size: 14, weight: .semibold, design: .rounded))
                            .foregroundStyle(.white)
                            .fixedSize(horizontal: false, vertical: true)
                    }
                    Spacer(minLength: 4)
                    Text(game.missionProgress)
                        .font(.system(size: 10, weight: .bold, design: .monospaced))
                        .foregroundStyle(.white.opacity(0.8))
                }
                .padding(14)
                .background(.black.opacity(0.58), in: RoundedRectangle(cornerRadius: 13))
                .overlay(RoundedRectangle(cornerRadius: 13).stroke(.white.opacity(0.16), lineWidth: 1))
                .padding(.horizontal, 18)
                .padding(.top, 18)

                Spacer()

                if let message = game.dialogue {
                    HStack(alignment: .top, spacing: 10) {
                        Image(systemName: "quote.bubble.fill")
                            .foregroundStyle(Color(red: 0.98, green: 0.76, blue: 0.35))
                        Text(message)
                            .font(.system(size: 13, weight: .medium, design: .rounded))
                            .foregroundStyle(.white)
                            .fixedSize(horizontal: false, vertical: true)
                    }
                    .padding(13)
                    .frame(maxWidth: .infinity, alignment: .leading)
                    .background(.black.opacity(0.72), in: RoundedRectangle(cornerRadius: 12))
                    .padding(.horizontal, 18)
                    .padding(.bottom, 12)
                }

                HStack(alignment: .bottom) {
                    VStack(spacing: 5) {
                        Text("MOVE")
                            .font(.system(size: 9, weight: .black, design: .rounded))
                            .tracking(1.5)
                            .foregroundStyle(.white.opacity(0.75))
                        TouchJoystick { x, y in game.move(horizontal: x, forward: y) }
                    }
                    Spacer()
                    VStack(spacing: 9) {
                        controlButton(
                            game.isDriving ? "EXIT" : "DRIVE",
                            symbol: game.isDriving ? "figure.walk" : "car.fill"
                        ) { game.toggleVehicle() }
                        controlButton("INTERACT", symbol: "hand.tap.fill") { game.interact() }
                        Button { game.reset() } label: {
                            Image(systemName: "arrow.counterclockwise")
                                .font(.system(size: 14, weight: .bold))
                                .frame(width: 46, height: 40)
                                .background(.black.opacity(0.56), in: Capsule())
                                .overlay(Capsule().stroke(.white.opacity(0.24), lineWidth: 1))
                        }
                    }
                    .foregroundStyle(.white)
                }
                .padding(.horizontal, 24)
                .padding(.bottom, 25)
            }
        }
        .preferredColorScheme(.dark)
        .statusBarHidden()
        .toolbar(.hidden, for: .navigationBar)
        .alert("Chapter complete", isPresented: $game.showChapterComplete) {
            Button("Keep exploring", role: .cancel) { }
        } message: {
            Text("First Light is complete. Free roam remains available while the next chapter is in development.")
        }
    }

    private func controlButton(_ title: String, symbol: String, action: @escaping () -> Void) -> some View {
        Button(action: action) {
            Label(title, systemImage: symbol)
                .font(.system(size: 10, weight: .heavy, design: .rounded))
                .tracking(0.6)
                .frame(width: 112, height: 42)
                .background(.black.opacity(0.62), in: Capsule())
                .overlay(Capsule().stroke(.white.opacity(0.28), lineWidth: 1))
        }
        .buttonStyle(.plain)
    }
}

private struct CitySceneView: UIViewRepresentable {
    @ObservedObject var controller: CityDemoController

    func makeUIView(context: Context) -> SCNView {
        let view = SCNView()
        view.scene = controller.scene
        view.pointOfView = controller.camera
        view.backgroundColor = UIColor(red: 0.91, green: 0.55, blue: 0.36, alpha: 1)
        view.antialiasingMode = .multisampling4X
        view.isPlaying = true
        view.rendersContinuously = true
        view.preferredFramesPerSecond = 60
        view.autoenablesDefaultLighting = false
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
    enum ChapterStep: String, Equatable {
        case meetMechanic
        case getCar
        case reachSafehouse
        case complete
    }

    let scene = SCNScene()
    let camera = SCNNode()
    private let player = SCNNode()
    private let vehicle = SCNNode()
    private let mechanic = SCNNode()
    private var isInVehicle = false
    private var chapterStep: ChapterStep = .meetMechanic

    @Published private(set) var isDriving = false
    @Published private(set) var radarPlayer = CGPoint(x: 0.5, y: 0.5)
    @Published private(set) var radarTarget = CGPoint(x: 0.5, y: 0.5)
    @Published private(set) var missionTitle = "CHAPTER 01 · FIRST LIGHT"
    @Published private(set) var objective = "Find Nico by the marina. He said he has a way out."
    @Published private(set) var missionProgress = "01 / 03"
    @Published private(set) var dialogue: String? = "MAYA: Six months away and this city still hasn't learned to slow down."
    @Published var showChapterComplete = false

    private var activeActor: SCNNode { isInVehicle ? vehicle : player }
    private let mechanicPosition = SCNVector3(-13, 0, 1)
    private let carPosition = SCNVector3(3, 0.55, 1)
    private let safehousePosition = SCNVector3(-31, 0.55, -31)

    init() {
        buildWorld()
        restoreProgress()
        updateCamera()
    }

    func move(horizontal: CGFloat, forward: CGFloat) {
        let speed: Float = isInVehicle ? 0.24 : 0.13
        let x = Float(horizontal) * speed
        let z = Float(forward) * speed
        activeActor.position.x = min(72, max(-72, activeActor.position.x + x))
        activeActor.position.z = min(72, max(-72, activeActor.position.z + z))
        if abs(x) + abs(z) > 0.001 {
            activeActor.eulerAngles.y = atan2(x, z)
        }
        updateCamera()
        updateObjectiveFromPosition()
    }

    func toggleVehicle() {
        if isInVehicle {
            player.position = SCNVector3(vehicle.position.x + 1.8, 0, vehicle.position.z)
            isInVehicle = false
        } else {
            let dx = player.position.x - vehicle.position.x
            let dz = player.position.z - vehicle.position.z
            if dx * dx + dz * dz < 25 {
                isInVehicle = true
                if chapterStep == .getCar {
                    chapterStep = .reachSafehouse
                    objective = "Drive Nico's car to the safehouse in the old quarter."
                    missionProgress = "03 / 03"
                    dialogue = "NICO: Don't take the highway. Everybody knows everybody on that road."
                }
            } else {
                dialogue = "MAYA: The car's over there. I need to get closer."
            }
        }
        isDriving = isInVehicle
        updateCamera()
        persistProgress()
    }

    func interact() {
        switch chapterStep {
        case .meetMechanic:
            let dx = player.position.x - mechanicPosition.x
            let dz = player.position.z - mechanicPosition.z
            if !isInVehicle && dx * dx + dz * dz < 100 {
                chapterStep = .getCar
                objective = "Nico left a car near the boulevard. Get in."
                missionProgress = "02 / 03"
                dialogue = "NICO: You came back at the worst possible time. Take the red car. I'll explain when you're safe."
            } else {
                dialogue = "MAYA: Nico said he'd be near the marina."
            }
        case .getCar:
            dialogue = "NICO: The red car. Don't make me repeat myself."
        case .reachSafehouse:
            if isInVehicle {
                dialogue = "MAYA: Keep moving. The safehouse is in the old quarter."
            } else {
                dialogue = "MAYA: I should get back in the car."
            }
        case .complete:
            dialogue = "MAYA: One night at a time. Tomorrow, we find out who set us up."
        }
        persistProgress()
    }

    func reset() {
        player.position = SCNVector3(0, 0, 4)
        vehicle.position = carPosition
        isInVehicle = false
        isDriving = false
        chapterStep = .meetMechanic
        missionTitle = "CHAPTER 01 · FIRST LIGHT"
        objective = "Find Nico by the marina. He said he has a way out."
        missionProgress = "01 / 03"
        dialogue = "MAYA: Six months away and this city still hasn't learned to slow down."
        mechanic.isHidden = false
        showChapterComplete = false
        updateCamera()
        persistProgress()
    }

    private func restoreProgress() {
        let defaults = UserDefaults.standard
        guard let rawStep = defaults.string(forKey: "victory.city.chapter") else { return }
        chapterStep = ChapterStep(rawValue: rawStep) ?? .meetMechanic
        player.position = SCNVector3(
            Float(defaults.double(forKey: "victory.city.player.x")),
            0,
            Float(defaults.double(forKey: "victory.city.player.z"))
        )
        vehicle.position = SCNVector3(
            Float(defaults.double(forKey: "victory.city.car.x")),
            0.55,
            Float(defaults.double(forKey: "victory.city.car.z"))
        )
        isInVehicle = defaults.bool(forKey: "victory.city.inVehicle")
        isDriving = isInVehicle
        switch chapterStep {
        case .meetMechanic:
            objective = "Find Nico by the marina. He said he has a way out."
            missionProgress = "01 / 03"
            dialogue = "MAYA: Six months away and this city still hasn't learned to slow down."
        case .getCar:
            objective = "Nico left a car near the boulevard. Get in."
            missionProgress = "02 / 03"
            dialogue = "NICO: Take the red car. I'll explain when you're safe."
        case .reachSafehouse:
            objective = "Drive Nico's car to the safehouse in the old quarter."
            missionProgress = "03 / 03"
            dialogue = "NICO: Don't take the highway. Everybody knows everybody on that road."
        case .complete:
            objective = "Safehouse reached. The first night is behind you."
            missionProgress = "COMPLETE"
            dialogue = "NICO: Lay low tonight. Tomorrow, we figure out who put your name on that list."
        }
    }

    private func persistProgress() {
        let defaults = UserDefaults.standard
        defaults.set(chapterStep.rawValue, forKey: "victory.city.chapter")
        defaults.set(Double(player.position.x), forKey: "victory.city.player.x")
        defaults.set(Double(player.position.z), forKey: "victory.city.player.z")
        defaults.set(Double(vehicle.position.x), forKey: "victory.city.car.x")
        defaults.set(Double(vehicle.position.z), forKey: "victory.city.car.z")
        defaults.set(isInVehicle, forKey: "victory.city.inVehicle")
    }

    private func updateObjectiveFromPosition() {
        guard chapterStep == .reachSafehouse, isInVehicle else { return }
        let dx = vehicle.position.x - safehousePosition.x
        let dz = vehicle.position.z - safehousePosition.z
        if dx * dx + dz * dz < 100 {
            chapterStep = .complete
            objective = "Safehouse reached. The first night is behind you."
            missionProgress = "COMPLETE"
            dialogue = "NICO: Lay low tonight. Tomorrow, we figure out who put your name on that list."
            showChapterComplete = true
            persistProgress()
        }
    }

    private func updateCamera() {
        let target = activeActor.position
        camera.position = SCNVector3(target.x, target.y + 8.2, target.z + 13.5)
        camera.look(at: SCNVector3(target.x, target.y + 0.7, target.z))
        updateRadar()
    }

    private func updateRadar() {
        func normalized(_ value: Float) -> CGFloat {
            CGFloat(min(1, max(0, (value + 75) / 150)))
        }
        radarPlayer = CGPoint(x: normalized(activeActor.position.x), y: normalized(activeActor.position.z))
        let destination: SCNVector3
        switch chapterStep {
        case .meetMechanic: destination = mechanicPosition
        case .getCar: destination = carPosition
        case .reachSafehouse, .complete: destination = safehousePosition
        }
        radarTarget = CGPoint(x: normalized(destination.x), y: normalized(destination.z))
    }

    private func buildWorld() {
        scene.rootNode.addChildNode(camera)
        let lens = SCNCamera()
        lens.fieldOfView = 66
        lens.zFar = 500
        camera.camera = lens

        scene.background.contents = UIColor(red: 0.91, green: 0.55, blue: 0.36, alpha: 1)
        scene.lightingEnvironment.intensity = 0.7

        let ambient = SCNNode()
        let ambientLight = SCNLight()
        ambientLight.type = .ambient
        ambientLight.intensity = 360
        ambientLight.color = UIColor(red: 0.72, green: 0.80, blue: 1.0, alpha: 1)
        ambient.light = ambientLight
        scene.rootNode.addChildNode(ambient)

        let sun = SCNNode()
        let sunlight = SCNLight()
        sunlight.type = .directional
        sunlight.intensity = 1150
        sunlight.color = UIColor(red: 1.0, green: 0.77, blue: 0.56, alpha: 1)
        sun.light = sunlight
        sun.eulerAngles = SCNVector3(-0.72, 0.45, 0)
        scene.rootNode.addChildNode(sun)

        let ground = SCNNode(geometry: SCNPlane(width: 190, height: 190))
        ground.eulerAngles.x = -.pi / 2
        ground.geometry?.firstMaterial?.diffuse.contents = UIColor(red: 0.27, green: 0.34, blue: 0.25, alpha: 1)
        ground.position.y = -0.12
        scene.rootNode.addChildNode(ground)

        // Coastal water and a promenade on the east side of the playable district.
        let water = SCNNode(geometry: SCNPlane(width: 42, height: 190))
        water.eulerAngles.x = -.pi / 2
        water.geometry?.firstMaterial?.diffuse.contents = UIColor(red: 0.08, green: 0.34, blue: 0.47, alpha: 1)
        water.position = SCNVector3(82, -0.04, 0)
        scene.rootNode.addChildNode(water)
        let promenade = SCNNode(geometry: SCNBox(width: 5, height: 0.16, length: 190, chamferRadius: 0))
        promenade.geometry?.firstMaterial?.diffuse.contents = UIColor(red: 0.72, green: 0.65, blue: 0.52, alpha: 1)
        promenade.position = SCNVector3(59, 0, 0)
        scene.rootNode.addChildNode(promenade)

        // A wider street grid with multiple blocks creates a small explorable district.
        for coordinate in stride(from: -60.0, through: 60.0, by: 30.0) {
            addRoad(width: 12, length: 150, position: SCNVector3(Float(coordinate), 0, 0), alongZ: true)
            addRoad(width: 150, length: 12, position: SCNVector3(0, 0.01, Float(coordinate)), alongZ: false)
            for mark in stride(from: -68.0, through: 68.0, by: 12.0) {
                addRoadMark(position: SCNVector3(Float(coordinate), 0.03, Float(mark)), alongZ: true)
                addRoadMark(position: SCNVector3(Float(mark), 0.031, Float(coordinate)), alongZ: false)
            }
        }

        let facades: [UIColor] = [
            UIColor(red: 0.82, green: 0.69, blue: 0.53, alpha: 1),
            UIColor(red: 0.57, green: 0.66, blue: 0.68, alpha: 1),
            UIColor(red: 0.75, green: 0.43, blue: 0.31, alpha: 1),
            UIColor(red: 0.65, green: 0.68, blue: 0.51, alpha: 1),
            UIColor(red: 0.76, green: 0.74, blue: 0.67, alpha: 1)
        ]
        for row in -3...3 {
            for column in -3...2 where !(row == 0 && column == 0) {
                let seed = abs(row * 7 + column * 11)
                let height = CGFloat(7 + (seed % 6) * 2)
                let width = CGFloat(9 + seed % 4)
                let depth = CGFloat(9 + (seed * 3) % 4)
                let building = SCNNode(geometry: SCNBox(width: width, height: height, length: depth, chamferRadius: 0.18))
                building.geometry?.firstMaterial?.diffuse.contents = facades[seed % facades.count]
                building.geometry?.firstMaterial?.roughness.contents = 0.82
                building.position = SCNVector3(Float(column) * 22 + 10, Float(height / 2), Float(row) * 22 + 10)
                scene.rootNode.addChildNode(building)
                addWindows(to: building, width: width, height: height, depth: depth)
                addRoofDetails(on: building, width: width, depth: depth, height: height, seed: seed)
            }
        }

        // Marina, palms, street lamps, parked traffic and small storefront details.
        addMarina()
        for point in [
            SCNVector3(-9, 0, 10), SCNVector3(10, 0, -9), SCNVector3(-10, 0, -10),
            SCNVector3(9, 0, 10), SCNVector3(42, 0, -18), SCNVector3(42, 0, 18),
            SCNVector3(-42, 0, 18), SCNVector3(-42, 0, -18)
        ] { addPalm(at: point) }
        for point in [
            SCNVector3(-18, 0, 12), SCNVector3(18, 0, -12),
            SCNVector3(-42, 0, -12), SCNVector3(42, 0, 12)
        ] { addStreetLamp(at: point) }
        addParkedCar(at: SCNVector3(-18, 0.48, -17), color: UIColor.darkGray)
        addParkedCar(at: SCNVector3(24, 0.48, 18), color: UIColor(red: 0.12, green: 0.36, blue: 0.56, alpha: 1))
        addParkedCar(at: SCNVector3(-42, 0.48, 42), color: UIColor(red: 0.74, green: 0.68, blue: 0.46, alpha: 1))
        addTrafficCar(at: SCNVector3(-55, 0.48, -30), color: UIColor(red: 0.78, green: 0.75, blue: 0.67, alpha: 1), travel: 110, duration: 42)
        addTrafficCar(at: SCNVector3(55, 0.48, 30), color: UIColor(red: 0.12, green: 0.34, blue: 0.48, alpha: 1), travel: -110, duration: 48)

        player.addChildNode(makeCharacter(
            shirt: UIColor(red: 0.13, green: 0.23, blue: 0.35, alpha: 1),
            pants: UIColor(red: 0.10, green: 0.12, blue: 0.16, alpha: 1)
        ))
        player.position = SCNVector3(0, 0, 4)
        scene.rootNode.addChildNode(player)

        mechanic.addChildNode(makeCharacter(
            shirt: UIColor(red: 0.82, green: 0.64, blue: 0.34, alpha: 1),
            pants: UIColor(red: 0.22, green: 0.20, blue: 0.17, alpha: 1)
        ))
        mechanic.position = mechanicPosition
        scene.rootNode.addChildNode(mechanic)

        buildPlayerVehicle()
    }

    private func buildPlayerVehicle() {
        vehicle.geometry = SCNBox(width: 2.0, height: 0.82, length: 3.8, chamferRadius: 0.28)
        vehicle.geometry?.firstMaterial?.diffuse.contents = UIColor(red: 0.72, green: 0.10, blue: 0.08, alpha: 1)
        vehicle.position = carPosition
        let cabin = SCNNode(geometry: SCNBox(width: 1.55, height: 0.72, length: 1.9, chamferRadius: 0.18))
        cabin.geometry?.firstMaterial?.diffuse.contents = UIColor(red: 0.10, green: 0.18, blue: 0.22, alpha: 1)
        cabin.position = SCNVector3(0, 0.72, -0.12)
        vehicle.addChildNode(cabin)
        for x: Float in [-0.92, 0.92] {
            for z: Float in [-1.2, 1.2] {
                let wheel = SCNNode(geometry: SCNCylinder(radius: 0.39, height: 0.22))
                wheel.geometry?.firstMaterial?.diffuse.contents = UIColor(white: 0.07, alpha: 1)
                wheel.eulerAngles.z = .pi / 2
                wheel.position = SCNVector3(x, -0.22, z)
                vehicle.addChildNode(wheel)
            }
        }
        scene.rootNode.addChildNode(vehicle)
    }

    private func addRoad(width: CGFloat, length: CGFloat, position: SCNVector3, alongZ: Bool) {
        let plane = SCNPlane(width: alongZ ? width : length, height: alongZ ? length : width)
        plane.firstMaterial?.diffuse.contents = UIColor(red: 0.12, green: 0.13, blue: 0.14, alpha: 1)
        let node = SCNNode(geometry: plane)
        node.eulerAngles.x = -.pi / 2
        node.position = position
        scene.rootNode.addChildNode(node)
    }

    private func addRoadMark(position: SCNVector3, alongZ: Bool) {
        let mark = SCNNode(geometry: SCNBox(width: alongZ ? 0.14 : 2.2, height: 0.025, length: alongZ ? 2.2 : 0.14, chamferRadius: 0))
        mark.geometry?.firstMaterial?.diffuse.contents = UIColor(red: 0.95, green: 0.79, blue: 0.39, alpha: 1)
        mark.position = position
        scene.rootNode.addChildNode(mark)
    }

    private func addPalm(at position: SCNVector3) {
        let trunk = SCNNode(geometry: SCNCylinder(radius: 0.20, height: 4.2))
        trunk.geometry?.firstMaterial?.diffuse.contents = UIColor(red: 0.42, green: 0.29, blue: 0.18, alpha: 1)
        trunk.position = SCNVector3(position.x, 2.1, position.z)
        scene.rootNode.addChildNode(trunk)
        for index in 0..<7 {
            let angle = Float(index) * (.pi * 2 / 7)
            let leaf = SCNNode(geometry: SCNCone(topRadius: 0.03, bottomRadius: 0.42, height: 2.5))
            leaf.geometry?.firstMaterial?.diffuse.contents = UIColor(red: 0.12, green: 0.34, blue: 0.19, alpha: 1)
            leaf.position = SCNVector3(position.x + cos(angle) * 0.65, 4.1, position.z + sin(angle) * 0.65)
            leaf.eulerAngles.z = -.pi / 2
            leaf.eulerAngles.y = angle
            scene.rootNode.addChildNode(leaf)
        }
    }

    private func addStreetLamp(at position: SCNVector3) {
        let pole = SCNNode(geometry: SCNCylinder(radius: 0.07, height: 4.8))
        pole.geometry?.firstMaterial?.diffuse.contents = UIColor(white: 0.12, alpha: 1)
        pole.position = SCNVector3(position.x, 2.4, position.z)
        scene.rootNode.addChildNode(pole)
        let head = SCNNode(geometry: SCNSphere(radius: 0.22))
        head.geometry?.firstMaterial?.diffuse.contents = UIColor(red: 1, green: 0.83, blue: 0.56, alpha: 1)
        head.position = SCNVector3(position.x, 4.75, position.z)
        scene.rootNode.addChildNode(head)
    }

    private func addParkedCar(at position: SCNVector3, color: UIColor) {
        let car = SCNNode(geometry: SCNBox(width: 1.8, height: 0.78, length: 3.2, chamferRadius: 0.2))
        car.geometry?.firstMaterial?.diffuse.contents = color
        car.position = position
        let roof = SCNNode(geometry: SCNBox(width: 1.45, height: 0.62, length: 1.5, chamferRadius: 0.12))
        roof.geometry?.firstMaterial?.diffuse.contents = UIColor(white: 0.13, alpha: 1)
        roof.position.y = 0.65
        car.addChildNode(roof)
        scene.rootNode.addChildNode(car)
    }

    private func addTrafficCar(at position: SCNVector3, color: UIColor, travel: Float, duration: TimeInterval) {
        let traffic = SCNNode()
        let body = SCNNode(geometry: SCNBox(width: 1.75, height: 0.72, length: 3.1, chamferRadius: 0.18))
        body.geometry?.firstMaterial?.diffuse.contents = color
        traffic.addChildNode(body)
        let cabin = SCNNode(geometry: SCNBox(width: 1.42, height: 0.58, length: 1.48, chamferRadius: 0.12))
        cabin.geometry?.firstMaterial?.diffuse.contents = UIColor(red: 0.10, green: 0.16, blue: 0.19, alpha: 1)
        cabin.position.y = 0.62
        traffic.addChildNode(cabin)
        traffic.position = position
        let forward = SCNAction.moveBy(x: CGFloat(travel), y: 0, z: 0, duration: duration)
        let reverse = SCNAction.moveBy(x: CGFloat(-travel), y: 0, z: 0, duration: duration)
        traffic.runAction(.repeatForever(.sequence([forward, reverse])))
        scene.rootNode.addChildNode(traffic)
    }

    private func makeCharacter(shirt: UIColor, pants: UIColor) -> SCNNode {
        let character = SCNNode()

        let torso = SCNNode(geometry: SCNCapsule(capRadius: 0.27, height: 0.86))
        torso.geometry?.firstMaterial?.diffuse.contents = shirt
        torso.position.y = 1.18
        character.addChildNode(torso)

        let head = SCNNode(geometry: SCNSphere(radius: 0.23))
        head.geometry?.firstMaterial?.diffuse.contents = UIColor(red: 0.72, green: 0.52, blue: 0.39, alpha: 1)
        head.position.y = 1.88
        character.addChildNode(head)

        for side: Float in [-1, 1] {
            let leg = SCNNode(geometry: SCNCylinder(radius: 0.12, height: 0.72))
            leg.geometry?.firstMaterial?.diffuse.contents = pants
            leg.position = SCNVector3(side * 0.16, 0.40, 0)
            character.addChildNode(leg)

            let arm = SCNNode(geometry: SCNCapsule(capRadius: 0.10, height: 0.62))
            arm.geometry?.firstMaterial?.diffuse.contents = shirt
            arm.position = SCNVector3(side * 0.36, 1.20, 0)
            arm.eulerAngles.z = side * 0.12
            character.addChildNode(arm)
        }

        let idle = SCNAction.sequence([
            .moveBy(x: 0, y: 0.035, z: 0, duration: 1.1),
            .moveBy(x: 0, y: -0.035, z: 0, duration: 1.1)
        ])
        torso.runAction(.repeatForever(idle))
        return character
    }

    private func addMarina() {
        let dock = SCNNode(geometry: SCNBox(width: 23, height: 0.28, length: 7, chamferRadius: 0.08))
        dock.geometry?.firstMaterial?.diffuse.contents = UIColor(red: 0.48, green: 0.34, blue: 0.22, alpha: 1)
        dock.position = SCNVector3(-18, 0.12, 3)
        scene.rootNode.addChildNode(dock)
        for x: Float in stride(from: -28.0, through: -8.0, by: 4.0) {
            let post = SCNNode(geometry: SCNCylinder(radius: 0.18, height: 1.4))
            post.geometry?.firstMaterial?.diffuse.contents = UIColor.brown
            post.position = SCNVector3(x, -0.35, 6.2)
            scene.rootNode.addChildNode(post)
        }
        let sign = SCNNode(geometry: SCNBox(width: 7, height: 1.5, length: 0.18, chamferRadius: 0.05))
        sign.geometry?.firstMaterial?.diffuse.contents = UIColor(red: 0.10, green: 0.27, blue: 0.30, alpha: 1)
        sign.position = SCNVector3(-18, 2.8, -1.2)
        scene.rootNode.addChildNode(sign)
    }

    private func addWindows(to building: SCNNode, width: CGFloat, height: CGFloat, depth: CGFloat) {
        let material = SCNMaterial()
        material.diffuse.contents = UIColor(red: 0.31, green: 0.48, blue: 0.55, alpha: 1)
        material.metalness.contents = 0.18
        let windowWidth = max(0.4, min(0.72, width / 12))
        let rows = max(1, Int(height / 2.4))
        let columns = max(1, Int(width / 1.9))
        for row in 0..<rows {
            for column in 0..<columns {
                let window = SCNNode(geometry: SCNPlane(width: windowWidth, height: 0.82))
                window.geometry?.materials = [material]
                window.position = SCNVector3(
                    Float(-width / 2 + CGFloat(column + 1) * width / CGFloat(columns + 1)),
                    Float(-height / 2 + CGFloat(row + 1) * height / CGFloat(rows + 1)),
                    Float(depth / 2 + 0.015)
                )
                building.addChildNode(window)
            }
        }
    }

    private func addRoofDetails(on building: SCNNode, width: CGFloat, depth: CGFloat, height: CGFloat, seed: Int) {
        let unit = SCNNode(geometry: SCNBox(width: 1.2, height: 0.8, length: 1.2, chamferRadius: 0.05))
        unit.geometry?.firstMaterial?.diffuse.contents = UIColor(white: 0.32, alpha: 1)
        unit.position = SCNVector3(Float((seed % 3) - 1), Float(height / 2 + 0.4), Float((seed % 2) - 1))
        building.addChildNode(unit)
    }
}

private struct RadarMapView: View {
    let player: CGPoint
    let target: CGPoint

    var body: some View {
        Canvas { context, size in
            let bounds = CGRect(origin: .zero, size: size)
            context.fill(Path(roundedRect: bounds, cornerRadius: 12), with: .color(.black.opacity(0.62)))

            var streets = Path()
            for fraction in [0.18, 0.38, 0.62, 0.82] {
                let x = size.width * fraction
                let y = size.height * fraction
                streets.move(to: CGPoint(x: x, y: 0))
                streets.addLine(to: CGPoint(x: x, y: size.height))
                streets.move(to: CGPoint(x: 0, y: y))
                streets.addLine(to: CGPoint(x: size.width, y: y))
            }
            context.stroke(streets, with: .color(.white.opacity(0.20)), lineWidth: 3)

            var coast = Path()
            coast.move(to: CGPoint(x: size.width * 0.91, y: 0))
            coast.addLine(to: CGPoint(x: size.width * 0.91, y: size.height))
            context.stroke(coast, with: .color(Color(red: 0.22, green: 0.68, blue: 0.82)), lineWidth: 5)

            let goal = CGPoint(x: target.x * size.width, y: target.y * size.height)
            let playerPoint = CGPoint(x: player.x * size.width, y: player.y * size.height)
            let marker = CGRect(x: goal.x - 5, y: goal.y - 5, width: 10, height: 10)
            context.fill(Path(ellipseIn: marker), with: .color(Color(red: 1, green: 0.76, blue: 0.28)))
            let playerMarker = CGRect(x: playerPoint.x - 4, y: playerPoint.y - 4, width: 8, height: 8)
            context.fill(Path(ellipseIn: playerMarker), with: .color(.cyan))
            context.stroke(Path(roundedRect: bounds, cornerRadius: 12), with: .color(.white.opacity(0.35)), lineWidth: 1)
        }
        .clipShape(RoundedRectangle(cornerRadius: 12))
        .overlay(alignment: .bottomLeading) {
            Text("N")
                .font(.system(size: 8, weight: .black, design: .rounded))
                .foregroundStyle(.white.opacity(0.85))
                .padding(5)
        }
        .accessibilityLabel("Mini map showing your position and mission destination")
    }
}

private struct TouchJoystick: View {
    let onMove: (CGFloat, CGFloat) -> Void
    @State private var knob = CGSize.zero

    var body: some View {
        ZStack {
            Circle()
                .fill(.black.opacity(0.48))
                .frame(width: 118, height: 118)
                .overlay(Circle().stroke(.white.opacity(0.32), lineWidth: 1))
            Circle()
                .fill(.white.opacity(0.9))
                .frame(width: 48, height: 48)
                .shadow(color: .black.opacity(0.28), radius: 5, y: 2)
                .offset(knob)
        }
        .frame(width: 118, height: 118)
        .contentShape(Circle())
        .gesture(
            DragGesture(minimumDistance: 0)
                .onChanged { value in
                    let limit: CGFloat = 35
                    let dx = value.translation.width
                    let dy = value.translation.height
                    let length = max(1, hypot(dx, dy))
                    let scale = min(1, limit / length)
                    knob = CGSize(width: dx * scale, height: dy * scale)
                    onMove(knob.width / limit, -knob.height / limit)
                }
                .onEnded { _ in knob = .zero }
        )
        .accessibilityLabel("Movement joystick")
    }
}
