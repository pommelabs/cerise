// cerise: the Swift side of modern collection and table views: cell
// accessories, cell and supplementary registrations, and diffable data
// sources with their snapshots. Written from Apple's documentation of these
// APIs; the data sources reload their view when a snapshot is applied.

import Foundation

// MARK: - Cell accessories

@available(iOS 14.0, *)
public struct UICellAccessory: Equatable {
    public enum DisplayedState: Hashable, Sendable {
        case always
        case whenEditing
        case whenNotEditing
    }

    public enum LayoutDimension: Equatable, Sendable {
        case standard
        case actual
        case custom(CGFloat)
    }

    public enum Placement: Equatable, Sendable {
        case leading(displayed: DisplayedState = .always, at: @Sendable ([UICellAccessory]) -> Int = { _ in 0 })
        case trailing(displayed: DisplayedState = .always, at: @Sendable ([UICellAccessory]) -> Int = { _ in 0 })

        public static func == (lhs: Placement, rhs: Placement) -> Bool {
            switch (lhs, rhs) {
            case (.leading(let a, _), .leading(let b, _)), (.trailing(let a, _), .trailing(let b, _)):
                return a == b
            default:
                return false
            }
        }
    }

    public struct DisclosureIndicatorOptions: Equatable {
        public var isHidden: Bool?
        public var reservedLayoutWidth: LayoutDimension?
        public var tintColor: UIColor?
        public init(isHidden: Bool? = nil, reservedLayoutWidth: LayoutDimension? = nil, tintColor: UIColor? = nil) {
            self.isHidden = isHidden
            self.reservedLayoutWidth = reservedLayoutWidth
            self.tintColor = tintColor
        }
    }

    public struct DetailOptions: Equatable {
        public var isHidden: Bool?
        public var reservedLayoutWidth: LayoutDimension?
        public var tintColor: UIColor?
        public init(isHidden: Bool? = nil, reservedLayoutWidth: LayoutDimension? = nil, tintColor: UIColor? = nil) {
            self.isHidden = isHidden
            self.reservedLayoutWidth = reservedLayoutWidth
            self.tintColor = tintColor
        }
    }

    public struct CheckmarkOptions: Equatable {
        public var isHidden: Bool?
        public var reservedLayoutWidth: LayoutDimension?
        public var tintColor: UIColor?
        public init(isHidden: Bool? = nil, reservedLayoutWidth: LayoutDimension? = nil, tintColor: UIColor? = nil) {
            self.isHidden = isHidden
            self.reservedLayoutWidth = reservedLayoutWidth
            self.tintColor = tintColor
        }
    }

    public struct DeleteOptions: Equatable {
        public var isHidden: Bool?
        public var reservedLayoutWidth: LayoutDimension?
        public var tintColor: UIColor?
        public var backgroundColor: UIColor?
        public init(isHidden: Bool? = nil, reservedLayoutWidth: LayoutDimension? = nil, tintColor: UIColor? = nil, backgroundColor: UIColor? = nil) {
            self.isHidden = isHidden
            self.reservedLayoutWidth = reservedLayoutWidth
            self.tintColor = tintColor
            self.backgroundColor = backgroundColor
        }
    }

    public struct InsertOptions: Equatable {
        public var isHidden: Bool?
        public var reservedLayoutWidth: LayoutDimension?
        public var tintColor: UIColor?
        public var backgroundColor: UIColor?
        public init(isHidden: Bool? = nil, reservedLayoutWidth: LayoutDimension? = nil, tintColor: UIColor? = nil, backgroundColor: UIColor? = nil) {
            self.isHidden = isHidden
            self.reservedLayoutWidth = reservedLayoutWidth
            self.tintColor = tintColor
            self.backgroundColor = backgroundColor
        }
    }

    public struct ReorderOptions: Equatable {
        public var isHidden: Bool?
        public var reservedLayoutWidth: LayoutDimension?
        public var tintColor: UIColor?
        public var showsVerticalSeparator: Bool
        public init(isHidden: Bool? = nil, reservedLayoutWidth: LayoutDimension? = nil, tintColor: UIColor? = nil, showsVerticalSeparator: Bool = true) {
            self.isHidden = isHidden
            self.reservedLayoutWidth = reservedLayoutWidth
            self.tintColor = tintColor
            self.showsVerticalSeparator = showsVerticalSeparator
        }
    }

    public struct MultiselectOptions: Equatable {
        public var isHidden: Bool?
        public var reservedLayoutWidth: LayoutDimension?
        public var tintColor: UIColor?
        public var backgroundColor: UIColor?
        public init(isHidden: Bool? = nil, reservedLayoutWidth: LayoutDimension? = nil, tintColor: UIColor? = nil, backgroundColor: UIColor? = nil) {
            self.isHidden = isHidden
            self.reservedLayoutWidth = reservedLayoutWidth
            self.tintColor = tintColor
            self.backgroundColor = backgroundColor
        }
    }

    public struct OutlineDisclosureOptions: Equatable {
        public enum Style: Sendable {
            case automatic
            case header
            case cell
        }
        public var style: Style
        public var isHidden: Bool?
        public var reservedLayoutWidth: LayoutDimension?
        public var tintColor: UIColor?
        public init(style: Style = .automatic, isHidden: Bool? = nil, reservedLayoutWidth: LayoutDimension? = nil, tintColor: UIColor? = nil) {
            self.style = style
            self.isHidden = isHidden
            self.reservedLayoutWidth = reservedLayoutWidth
            self.tintColor = tintColor
        }
    }

    public struct LabelOptions: Equatable {
        public var isHidden: Bool?
        public var reservedLayoutWidth: LayoutDimension?
        public var tintColor: UIColor?
        public var font: UIFont?
        public var adjustsFontForContentSizeCategory: Bool
        public init(isHidden: Bool? = nil, reservedLayoutWidth: LayoutDimension? = nil, tintColor: UIColor? = nil, font: UIFont? = nil, adjustsFontForContentSizeCategory: Bool = true) {
            self.isHidden = isHidden
            self.reservedLayoutWidth = reservedLayoutWidth
            self.tintColor = tintColor
            self.font = font
            self.adjustsFontForContentSizeCategory = adjustsFontForContentSizeCategory
        }
    }

    public struct CustomViewConfiguration: Equatable {
        public var customView: UIView
        public var placement: Placement
        public var isHidden: Bool?
        public var reservedLayoutWidth: LayoutDimension
        public var tintColor: UIColor?
        public var maintainsFixedSize: Bool
        public init(customView: UIView, placement: Placement, isHidden: Bool? = nil, reservedLayoutWidth: LayoutDimension = .standard, tintColor: UIColor? = nil, maintainsFixedSize: Bool = false) {
            self.customView = customView
            self.placement = placement
            self.isHidden = isHidden
            self.reservedLayoutWidth = reservedLayoutWidth
            self.tintColor = tintColor
            self.maintainsFixedSize = maintainsFixedSize
        }
    }

    public enum AccessoryType: Equatable {
        case disclosureIndicator
        case detail
        case checkmark
        case delete
        case insert
        case reorder
        case multiselect
        case outlineDisclosure
        case label
        case customView
    }

    public let accessoryType: AccessoryType
    public let displayedState: DisplayedState
    internal let customViewConfiguration: CustomViewConfiguration?
    internal let text: String?
    internal let actionHandler: (() -> Void)?

    private init(_ type: AccessoryType, displayed: DisplayedState, custom: CustomViewConfiguration? = nil, text: String? = nil, actionHandler: (() -> Void)? = nil) {
        accessoryType = type
        displayedState = displayed
        customViewConfiguration = custom
        self.text = text
        self.actionHandler = actionHandler
    }

    public static func == (lhs: UICellAccessory, rhs: UICellAccessory) -> Bool {
        lhs.accessoryType == rhs.accessoryType && lhs.displayedState == rhs.displayedState
            && lhs.customViewConfiguration == rhs.customViewConfiguration && lhs.text == rhs.text
    }

    public static func disclosureIndicator(displayed: DisplayedState = .always, options: DisclosureIndicatorOptions = DisclosureIndicatorOptions()) -> UICellAccessory {
        UICellAccessory(.disclosureIndicator, displayed: displayed)
    }

    public static func detail(displayed: DisplayedState = .whenNotEditing, options: DetailOptions = DetailOptions(), actionHandler: (() -> Void)? = nil) -> UICellAccessory {
        UICellAccessory(.detail, displayed: displayed, actionHandler: actionHandler)
    }

    public static func checkmark(displayed: DisplayedState = .always, options: CheckmarkOptions = CheckmarkOptions()) -> UICellAccessory {
        UICellAccessory(.checkmark, displayed: displayed)
    }

    public static func delete(displayed: DisplayedState = .whenEditing, options: DeleteOptions = DeleteOptions(), actionHandler: (() -> Void)? = nil) -> UICellAccessory {
        UICellAccessory(.delete, displayed: displayed, actionHandler: actionHandler)
    }

    public static func insert(displayed: DisplayedState = .whenEditing, options: InsertOptions = InsertOptions(), actionHandler: (() -> Void)? = nil) -> UICellAccessory {
        UICellAccessory(.insert, displayed: displayed, actionHandler: actionHandler)
    }

    public static func reorder(displayed: DisplayedState = .whenEditing, options: ReorderOptions = ReorderOptions()) -> UICellAccessory {
        UICellAccessory(.reorder, displayed: displayed)
    }

    public static func multiselect(displayed: DisplayedState = .whenEditing, options: MultiselectOptions = MultiselectOptions()) -> UICellAccessory {
        UICellAccessory(.multiselect, displayed: displayed)
    }

    public static func outlineDisclosure(displayed: DisplayedState = .always, options: OutlineDisclosureOptions = OutlineDisclosureOptions(), actionHandler: (() -> Void)? = nil) -> UICellAccessory {
        UICellAccessory(.outlineDisclosure, displayed: displayed, actionHandler: actionHandler)
    }

    public static func label(text: String, displayed: DisplayedState = .always, options: LabelOptions = LabelOptions()) -> UICellAccessory {
        UICellAccessory(.label, displayed: displayed, text: text)
    }

    public static func customView(configuration: CustomViewConfiguration) -> UICellAccessory {
        UICellAccessory(.customView, displayed: .always, custom: configuration)
    }
}

@available(iOS 14.0, *)
private final class _UICellAccessoryBox: NSObject {
    let accessory: UICellAccessory
    init(_ accessory: UICellAccessory) { self.accessory = accessory }
}

@available(iOS 14.0, *)
extension UICollectionViewListCell {
    public var accessories: [UICellAccessory] {
        get { __accessories.compactMap { ($0 as? _UICellAccessoryBox)?.accessory } }
        set { __accessories = newValue.map(_UICellAccessoryBox.init) }
    }
}

// MARK: - Registrations

@available(iOS 14.0, *)
extension UICollectionView {
    @MainActor
    public struct CellRegistration<Cell, Item> where Cell: UICollectionViewCell {
        public typealias Handler = (Cell, IndexPath, Item) -> Void

        let reuseIdentifier: String
        let nib: UINib?
        let handler: Handler

        public init(handler: @escaping Handler) {
            self.reuseIdentifier = "cerise.cell.\(UUID().uuidString)"
            self.nib = nil
            self.handler = handler
        }

        public init(cellNib: UINib, handler: @escaping Handler) {
            self.reuseIdentifier = "cerise.cell.\(UUID().uuidString)"
            self.nib = cellNib
            self.handler = handler
        }
    }

    @MainActor
    public struct SupplementaryRegistration<Supplementary> where Supplementary: UICollectionReusableView {
        public typealias Handler = (Supplementary, String, IndexPath) -> Void

        let elementKind: String
        let reuseIdentifier: String
        let nib: UINib?
        let handler: Handler

        public init(elementKind: String, handler: @escaping Handler) {
            self.elementKind = elementKind
            self.reuseIdentifier = "cerise.supplementary.\(UUID().uuidString)"
            self.nib = nil
            self.handler = handler
        }

        public init(supplementaryNib: UINib, elementKind: String, handler: @escaping Handler) {
            self.elementKind = elementKind
            self.reuseIdentifier = "cerise.supplementary.\(UUID().uuidString)"
            self.nib = supplementaryNib
            self.handler = handler
        }
    }

    public func dequeueConfiguredReusableCell<Cell, Item>(using registration: CellRegistration<Cell, Item>, for indexPath: IndexPath, item: Item?) -> Cell where Cell: UICollectionViewCell {
        if let nib = registration.nib {
            register(nib, forCellWithReuseIdentifier: registration.reuseIdentifier)
        } else {
            register(Cell.self, forCellWithReuseIdentifier: registration.reuseIdentifier)
        }
        let cell = dequeueReusableCell(withReuseIdentifier: registration.reuseIdentifier, for: indexPath) as! Cell
        if let item {
            registration.handler(cell, indexPath, item)
        }
        return cell
    }

    public func dequeueConfiguredReusableSupplementary<Supplementary>(using registration: SupplementaryRegistration<Supplementary>, for indexPath: IndexPath) -> Supplementary where Supplementary: UICollectionReusableView {
        if let nib = registration.nib {
            register(nib, forSupplementaryViewOfKind: registration.elementKind, withReuseIdentifier: registration.reuseIdentifier)
        } else {
            register(Supplementary.self, forSupplementaryViewOfKind: registration.elementKind, withReuseIdentifier: registration.reuseIdentifier)
        }
        let view = dequeueReusableSupplementaryView(ofKind: registration.elementKind, withReuseIdentifier: registration.reuseIdentifier, for: indexPath) as! Supplementary
        registration.handler(view, registration.elementKind, indexPath)
        return view
    }
}

// MARK: - Snapshots

@available(iOS 13.0, *)
public struct NSDiffableDataSourceSnapshot<SectionIdentifierType, ItemIdentifierType>: Sendable
where SectionIdentifierType: Hashable & Sendable, ItemIdentifierType: Hashable & Sendable {
    private var sections: [SectionIdentifierType] = []
    private var itemsBySection: [SectionIdentifierType: [ItemIdentifierType]] = [:]
    public private(set) var reloadedSectionIdentifiers: [SectionIdentifierType] = []
    public private(set) var reloadedItemIdentifiers: [ItemIdentifierType] = []
    public private(set) var reconfiguredItemIdentifiers: [ItemIdentifierType] = []

    public init() {}

    public var numberOfItems: Int { sections.reduce(0) { $0 + (itemsBySection[$1]?.count ?? 0) } }
    public var numberOfSections: Int { sections.count }
    public var sectionIdentifiers: [SectionIdentifierType] { sections }
    public var itemIdentifiers: [ItemIdentifierType] { sections.flatMap { itemsBySection[$0] ?? [] } }

    public func numberOfItems(inSection identifier: SectionIdentifierType) -> Int {
        guard let items = itemsBySection[identifier] else {
            fatalError("Invalid parameter not satisfying: section != NSNotFound")
        }
        return items.count
    }

    public func itemIdentifiers(inSection identifier: SectionIdentifierType) -> [ItemIdentifierType] {
        guard let items = itemsBySection[identifier] else {
            fatalError("Invalid parameter not satisfying: section != NSNotFound")
        }
        return items
    }

    public func sectionIdentifier(containingItem identifier: ItemIdentifierType) -> SectionIdentifierType? {
        sections.first { itemsBySection[$0]?.contains(identifier) == true }
    }

    public func indexOfItem(_ identifier: ItemIdentifierType) -> Int? {
        itemIdentifiers.firstIndex(of: identifier)
    }

    public func indexOfSection(_ identifier: SectionIdentifierType) -> Int? {
        sections.firstIndex(of: identifier)
    }

    public mutating func appendItems(_ identifiers: [ItemIdentifierType], toSection sectionIdentifier: SectionIdentifierType? = nil) {
        guard let section = sectionIdentifier ?? sections.last else {
            fatalError("There are currently no sections in the data source. Please add a section first.")
        }
        guard itemsBySection[section] != nil else {
            fatalError("Invalid section identifier: the section is not in the snapshot.")
        }
        itemsBySection[section]!.append(contentsOf: identifiers)
    }

    private func location(of item: ItemIdentifierType) -> (SectionIdentifierType, Int)? {
        for section in sections {
            if let index = itemsBySection[section]?.firstIndex(of: item) {
                return (section, index)
            }
        }
        return nil
    }

    public mutating func insertItems(_ identifiers: [ItemIdentifierType], beforeItem beforeIdentifier: ItemIdentifierType) {
        guard let (section, index) = location(of: beforeIdentifier) else {
            fatalError("Invalid item identifier: the item is not in the snapshot.")
        }
        itemsBySection[section]!.insert(contentsOf: identifiers, at: index)
    }

    public mutating func insertItems(_ identifiers: [ItemIdentifierType], afterItem afterIdentifier: ItemIdentifierType) {
        guard let (section, index) = location(of: afterIdentifier) else {
            fatalError("Invalid item identifier: the item is not in the snapshot.")
        }
        itemsBySection[section]!.insert(contentsOf: identifiers, at: index + 1)
    }

    public mutating func deleteItems(_ identifiers: [ItemIdentifierType]) {
        let doomed = Set(identifiers)
        for section in sections {
            itemsBySection[section]!.removeAll { doomed.contains($0) }
        }
    }

    public mutating func deleteAllItems() {
        sections = []
        itemsBySection = [:]
        reloadedSectionIdentifiers = []
        reloadedItemIdentifiers = []
        reconfiguredItemIdentifiers = []
    }

    public mutating func moveItem(_ identifier: ItemIdentifierType, beforeItem toIdentifier: ItemIdentifierType) {
        deleteItems([identifier])
        insertItems([identifier], beforeItem: toIdentifier)
    }

    public mutating func moveItem(_ identifier: ItemIdentifierType, afterItem toIdentifier: ItemIdentifierType) {
        deleteItems([identifier])
        insertItems([identifier], afterItem: toIdentifier)
    }

    public mutating func reloadItems(_ identifiers: [ItemIdentifierType]) {
        reloadedItemIdentifiers.append(contentsOf: identifiers)
    }

    @available(iOS 15.0, *)
    public mutating func reconfigureItems(_ identifiers: [ItemIdentifierType]) {
        reconfiguredItemIdentifiers.append(contentsOf: identifiers)
    }

    public mutating func appendSections(_ identifiers: [SectionIdentifierType]) {
        for section in identifiers where itemsBySection[section] == nil {
            sections.append(section)
            itemsBySection[section] = []
        }
    }

    public mutating func insertSections(_ identifiers: [SectionIdentifierType], beforeSection toIdentifier: SectionIdentifierType) {
        guard let index = sections.firstIndex(of: toIdentifier) else {
            fatalError("Invalid section identifier: the section is not in the snapshot.")
        }
        let new = identifiers.filter { itemsBySection[$0] == nil }
        sections.insert(contentsOf: new, at: index)
        for section in new { itemsBySection[section] = [] }
    }

    public mutating func insertSections(_ identifiers: [SectionIdentifierType], afterSection toIdentifier: SectionIdentifierType) {
        guard let index = sections.firstIndex(of: toIdentifier) else {
            fatalError("Invalid section identifier: the section is not in the snapshot.")
        }
        let new = identifiers.filter { itemsBySection[$0] == nil }
        sections.insert(contentsOf: new, at: index + 1)
        for section in new { itemsBySection[section] = [] }
    }

    public mutating func deleteSections(_ identifiers: [SectionIdentifierType]) {
        let doomed = Set(identifiers)
        sections.removeAll { doomed.contains($0) }
        for section in identifiers { itemsBySection[section] = nil }
    }

    public mutating func moveSection(_ identifier: SectionIdentifierType, beforeSection toIdentifier: SectionIdentifierType) {
        sections.removeAll { $0 == identifier }
        let index = sections.firstIndex(of: toIdentifier) ?? sections.endIndex
        sections.insert(identifier, at: index)
    }

    public mutating func moveSection(_ identifier: SectionIdentifierType, afterSection toIdentifier: SectionIdentifierType) {
        sections.removeAll { $0 == identifier }
        let index = sections.firstIndex(of: toIdentifier).map { $0 + 1 } ?? sections.endIndex
        sections.insert(identifier, at: index)
    }

    public mutating func reloadSections(_ identifiers: [SectionIdentifierType]) {
        reloadedSectionIdentifiers.append(contentsOf: identifiers)
    }

    @available(iOS 15.0, *)
    public mutating func reconfigureSections(_ identifiers: [SectionIdentifierType]) {
        reloadedSectionIdentifiers.append(contentsOf: identifiers)
    }

    internal mutating func _replaceItems(inSection section: SectionIdentifierType, with items: [ItemIdentifierType]) {
        if itemsBySection[section] == nil {
            sections.append(section)
        }
        itemsBySection[section] = items
    }
}

@available(iOS 14.0, *)
public struct NSDiffableDataSourceSectionSnapshot<ItemIdentifierType>: Sendable where ItemIdentifierType: Hashable & Sendable {
    private struct Node: Sendable {
        var item: ItemIdentifierType
        var parent: ItemIdentifierType?
        var level: Int
    }

    // Items in depth-first order, each with its parent.
    private var nodes: [Node] = []
    private var expanded: Set<ItemIdentifierType> = []

    public init() {}

    public var items: [ItemIdentifierType] { nodes.map(\.item) }
    public var rootItems: [ItemIdentifierType] { nodes.filter { $0.parent == nil }.map(\.item) }

    public var visibleItems: [ItemIdentifierType] {
        nodes.filter { isVisible($0.item) }.map(\.item)
    }

    private func node(_ item: ItemIdentifierType) -> Node? { nodes.first { $0.item == item } }

    public func contains(_ item: ItemIdentifierType) -> Bool { node(item) != nil }
    public func index(of item: ItemIdentifierType) -> Int? { nodes.firstIndex { $0.item == item } }
    public func level(of item: ItemIdentifierType) -> Int { node(item)?.level ?? 0 }
    public func parent(of child: ItemIdentifierType) -> ItemIdentifierType? { node(child)?.parent }
    public func isExpanded(_ item: ItemIdentifierType) -> Bool { expanded.contains(item) }

    public func isVisible(_ item: ItemIdentifierType) -> Bool {
        var current = parent(of: item)
        while let p = current {
            if !expanded.contains(p) { return false }
            current = parent(of: p)
        }
        return contains(item)
    }

    private func subtreeEnd(after index: Int) -> Int {
        let level = nodes[index].level
        var end = index + 1
        while end < nodes.count, nodes[end].level > level { end += 1 }
        return end
    }

    public mutating func append(_ items: [ItemIdentifierType], to parent: ItemIdentifierType? = nil) {
        if let parent {
            guard let p = index(of: parent) else {
                fatalError("Invalid parent item: the item is not in the snapshot.")
            }
            let level = nodes[p].level + 1
            nodes.insert(contentsOf: items.map { Node(item: $0, parent: parent, level: level) }, at: subtreeEnd(after: p))
        } else {
            nodes.append(contentsOf: items.map { Node(item: $0, parent: nil, level: 0) })
        }
    }

    public mutating func insert(_ items: [ItemIdentifierType], before item: ItemIdentifierType) {
        guard let i = index(of: item) else { fatalError("Invalid item: the item is not in the snapshot.") }
        let n = nodes[i]
        nodes.insert(contentsOf: items.map { Node(item: $0, parent: n.parent, level: n.level) }, at: i)
    }

    public mutating func insert(_ items: [ItemIdentifierType], after item: ItemIdentifierType) {
        guard let i = index(of: item) else { fatalError("Invalid item: the item is not in the snapshot.") }
        let n = nodes[i]
        nodes.insert(contentsOf: items.map { Node(item: $0, parent: n.parent, level: n.level) }, at: subtreeEnd(after: i))
    }

    public mutating func delete(_ items: [ItemIdentifierType]) {
        for item in items {
            guard let i = index(of: item) else { continue }
            nodes.removeSubrange(i..<subtreeEnd(after: i))
        }
    }

    public mutating func deleteAll() {
        nodes = []
        expanded = []
    }

    public mutating func expand(_ items: [ItemIdentifierType]) { expanded.formUnion(items) }
    public mutating func collapse(_ items: [ItemIdentifierType]) { expanded.subtract(items) }

    public func snapshot(of parent: ItemIdentifierType, includingParent: Bool = false) -> NSDiffableDataSourceSectionSnapshot<ItemIdentifierType> {
        var result = NSDiffableDataSourceSectionSnapshot<ItemIdentifierType>()
        guard let p = index(of: parent) else { return result }
        let start = includingParent ? p : p + 1
        let base = nodes[p].level + (includingParent ? 0 : 1)
        for n in nodes[start..<subtreeEnd(after: p)] {
            result.nodes.append(Node(item: n.item, parent: n.level == base ? nil : n.parent, level: n.level - base))
        }
        result.expanded = expanded.filter { result.contains($0) }
        return result
    }

    public func visualDescription() -> String {
        nodes.map { String(repeating: "  ", count: $0.level) + "\($0.item)" }.joined(separator: "\n")
    }
}

// MARK: - Data sources

/// A reorder the person made in a diffable data source.
@available(iOS 14.0, *)
public struct NSDiffableDataSourceTransaction<SectionIdentifierType, ItemIdentifierType>
where SectionIdentifierType: Hashable & Sendable, ItemIdentifierType: Hashable & Sendable {
    public let initialSnapshot: NSDiffableDataSourceSnapshot<SectionIdentifierType, ItemIdentifierType>
    public let finalSnapshot: NSDiffableDataSourceSnapshot<SectionIdentifierType, ItemIdentifierType>
    public let difference: CollectionDifference<ItemIdentifierType>
    public let sectionTransactions: [NSDiffableDataSourceSectionTransaction<SectionIdentifierType, ItemIdentifierType>]
}

/// The part of a reorder in one section.
@available(iOS 14.0, *)
public struct NSDiffableDataSourceSectionTransaction<SectionIdentifierType, ItemIdentifierType>
where SectionIdentifierType: Hashable & Sendable, ItemIdentifierType: Hashable & Sendable {
    public let sectionIdentifier: SectionIdentifierType
    public let initialSnapshot: NSDiffableDataSourceSectionSnapshot<ItemIdentifierType>
    public let finalSnapshot: NSDiffableDataSourceSectionSnapshot<ItemIdentifierType>
    public let difference: CollectionDifference<ItemIdentifierType>
}

@available(iOS 13.0, *)
@MainActor
@preconcurrency
open class UICollectionViewDiffableDataSource<SectionIdentifierType, ItemIdentifierType>: NSObject, UICollectionViewDataSource
where SectionIdentifierType: Hashable & Sendable, ItemIdentifierType: Hashable & Sendable {
    public typealias CellProvider = (UICollectionView, IndexPath, ItemIdentifierType) -> UICollectionViewCell?
    public typealias SupplementaryViewProvider = (UICollectionView, String, IndexPath) -> UICollectionReusableView?

    private weak var collectionView: UICollectionView?
    private let cellProvider: CellProvider
    private var current = NSDiffableDataSourceSnapshot<SectionIdentifierType, ItemIdentifierType>()
    private var sectionSnapshots: [SectionIdentifierType: NSDiffableDataSourceSectionSnapshot<ItemIdentifierType>] = [:]
    public var supplementaryViewProvider: SupplementaryViewProvider?

    public init(collectionView: UICollectionView, cellProvider: @escaping CellProvider) {
        self.collectionView = collectionView
        self.cellProvider = cellProvider
        super.init()
        collectionView.dataSource = self
    }

    private func reload(_ completion: (() -> Void)?) {
        collectionView?.reloadData()
        completion?()
    }

    open func apply(_ snapshot: NSDiffableDataSourceSnapshot<SectionIdentifierType, ItemIdentifierType>, animatingDifferences: Bool = true, completion: (() -> Void)? = nil) {
        current = snapshot
        sectionSnapshots = sectionSnapshots.filter { snapshot.indexOfSection($0.key) != nil }
        reload(completion)
    }

    @available(iOS 15.0, *)
    open func apply(_ snapshot: NSDiffableDataSourceSnapshot<SectionIdentifierType, ItemIdentifierType>, animatingDifferences: Bool = true) async {
        apply(snapshot, animatingDifferences: animatingDifferences, completion: nil)
    }

    @available(iOS 15.0, *)
    open func applySnapshotUsingReloadData(_ snapshot: NSDiffableDataSourceSnapshot<SectionIdentifierType, ItemIdentifierType>, completion: (() -> Void)? = nil) {
        apply(snapshot, animatingDifferences: false, completion: completion)
    }

    @available(iOS 15.0, *)
    open func applySnapshotUsingReloadData(_ snapshot: NSDiffableDataSourceSnapshot<SectionIdentifierType, ItemIdentifierType>) async {
        apply(snapshot, animatingDifferences: false, completion: nil)
    }

    @available(iOS 14.0, *)
    open func apply(_ snapshot: NSDiffableDataSourceSectionSnapshot<ItemIdentifierType>, to section: SectionIdentifierType, animatingDifferences: Bool = true, completion: (() -> Void)? = nil) {
        sectionSnapshots[section] = snapshot
        current._replaceItems(inSection: section, with: snapshot.visibleItems)
        reload(completion)
    }

    @available(iOS 15.0, *)
    open func apply(_ snapshot: NSDiffableDataSourceSectionSnapshot<ItemIdentifierType>, to section: SectionIdentifierType, animatingDifferences: Bool = true) async {
        apply(snapshot, to: section, animatingDifferences: animatingDifferences, completion: nil)
    }

    open func snapshot() -> NSDiffableDataSourceSnapshot<SectionIdentifierType, ItemIdentifierType> {
        current
    }

    @available(iOS 14.0, *)
    open func snapshot(for section: SectionIdentifierType) -> NSDiffableDataSourceSectionSnapshot<ItemIdentifierType> {
        if let s = sectionSnapshots[section] { return s }
        var s = NSDiffableDataSourceSectionSnapshot<ItemIdentifierType>()
        if current.indexOfSection(section) != nil {
            s.append(current.itemIdentifiers(inSection: section))
        }
        return s
    }

    open func itemIdentifier(for indexPath: IndexPath) -> ItemIdentifierType? {
        let sections = current.sectionIdentifiers
        guard indexPath.section >= 0, indexPath.section < sections.count else { return nil }
        let items = current.itemIdentifiers(inSection: sections[indexPath.section])
        guard indexPath.item >= 0, indexPath.item < items.count else { return nil }
        return items[indexPath.item]
    }

    open func indexPath(for itemIdentifier: ItemIdentifierType) -> IndexPath? {
        for (s, section) in current.sectionIdentifiers.enumerated() {
            if let i = current.itemIdentifiers(inSection: section).firstIndex(of: itemIdentifier) {
                return IndexPath(item: i, section: s)
            }
        }
        return nil
    }

    @available(iOS 15.0, *)
    open func sectionIdentifier(for index: Int) -> SectionIdentifierType? {
        let sections = current.sectionIdentifiers
        return index >= 0 && index < sections.count ? sections[index] : nil
    }

    @available(iOS 15.0, *)
    open func index(for sectionIdentifier: SectionIdentifierType) -> Int? {
        current.indexOfSection(sectionIdentifier)
    }

    @objc open func numberOfSections(in collectionView: UICollectionView) -> Int {
        current.numberOfSections
    }

    @objc open func collectionView(_ collectionView: UICollectionView, numberOfItemsInSection section: Int) -> Int {
        guard let id = sectionIdentifier(at: section) else { return 0 }
        return current.numberOfItems(inSection: id)
    }

    @objc open func collectionView(_ collectionView: UICollectionView, cellForItemAt indexPath: IndexPath) -> UICollectionViewCell {
        guard let item = itemIdentifier(for: indexPath), let cell = cellProvider(collectionView, indexPath, item) else {
            fatalError("UICollectionViewDiffableDataSource: the cell provider returned no cell for \(indexPath)")
        }
        return cell
    }

    @objc open func collectionView(_ collectionView: UICollectionView, viewForSupplementaryElementOfKind kind: String, at indexPath: IndexPath) -> UICollectionReusableView {
        guard let view = supplementaryViewProvider?(collectionView, kind, indexPath) else {
            fatalError("UICollectionViewDiffableDataSource: no supplementary view for \(kind) at \(indexPath)")
        }
        return view
    }

    @objc open func collectionView(_ collectionView: UICollectionView, canMoveItemAt indexPath: IndexPath) -> Bool {
        guard let canReorder = reorderingHandlers.canReorderItem, let item = itemIdentifier(for: indexPath) else {
            return false
        }
        return canReorder(item)
    }

    @objc open func collectionView(_ collectionView: UICollectionView, moveItemAt sourceIndexPath: IndexPath, to destinationIndexPath: IndexPath) {
        guard let item = itemIdentifier(for: sourceIndexPath),
              let destinationSection = sectionIdentifier(at: destinationIndexPath.section) else { return }
        let initial = current
        var final = current
        final.deleteItems([item])
        let others = final.itemIdentifiers(inSection: destinationSection)
        if destinationIndexPath.item < others.count {
            final.insertItems([item], beforeItem: others[destinationIndexPath.item])
        } else {
            final.appendItems([item], toSection: destinationSection)
        }
        let transaction = NSDiffableDataSourceTransaction(
            initialSnapshot: initial, finalSnapshot: final,
            difference: final.itemIdentifiers.difference(from: initial.itemIdentifiers),
            sectionTransactions: final.sectionIdentifiers.map { section in
                let before = initial.indexOfSection(section) == nil ? [] : initial.itemIdentifiers(inSection: section)
                let after = final.itemIdentifiers(inSection: section)
                var initialSection = NSDiffableDataSourceSectionSnapshot<ItemIdentifierType>()
                initialSection.append(before)
                var finalSection = NSDiffableDataSourceSectionSnapshot<ItemIdentifierType>()
                finalSection.append(after)
                return NSDiffableDataSourceSectionTransaction(
                    sectionIdentifier: section, initialSnapshot: initialSection, finalSnapshot: finalSection,
                    difference: after.difference(from: before))
            })
        reorderingHandlers.willReorder?(transaction)
        current = final
        reorderingHandlers.didReorder?(transaction)
    }

    /// What the data source does when the person drags items to reorder them.
    @available(iOS 14.0, *)
    public var reorderingHandlers = ReorderingHandlers()

    /// Closures that allow and follow reordering.
    @available(iOS 14.0, *)
    public struct ReorderingHandlers {
        /// Whether the person may move an item.
        public var canReorderItem: ((ItemIdentifierType) -> Bool)?
        /// Called before the data source applies a reorder.
        public var willReorder: ((NSDiffableDataSourceTransaction<SectionIdentifierType, ItemIdentifierType>) -> Void)?
        /// Called after the data source applies a reorder.
        public var didReorder: ((NSDiffableDataSourceTransaction<SectionIdentifierType, ItemIdentifierType>) -> Void)?
        public init() {}
    }

    private func sectionIdentifier(at index: Int) -> SectionIdentifierType? {
        let sections = current.sectionIdentifiers
        return index >= 0 && index < sections.count ? sections[index] : nil
    }
}

@available(iOS 13.0, *)
@MainActor
@preconcurrency
open class UITableViewDiffableDataSource<SectionIdentifierType, ItemIdentifierType>: NSObject, UITableViewDataSource
where SectionIdentifierType: Hashable & Sendable, ItemIdentifierType: Hashable & Sendable {
    public typealias CellProvider = (UITableView, IndexPath, ItemIdentifierType) -> UITableViewCell?

    private weak var tableView: UITableView?
    private let cellProvider: CellProvider
    private var current = NSDiffableDataSourceSnapshot<SectionIdentifierType, ItemIdentifierType>()
    public var defaultRowAnimation: UITableView.RowAnimation = .automatic

    public init(tableView: UITableView, cellProvider: @escaping CellProvider) {
        self.tableView = tableView
        self.cellProvider = cellProvider
        super.init()
        tableView.dataSource = self
    }

    open func apply(_ snapshot: NSDiffableDataSourceSnapshot<SectionIdentifierType, ItemIdentifierType>, animatingDifferences: Bool = true, completion: (() -> Void)? = nil) {
        current = snapshot
        tableView?.reloadData()
        completion?()
    }

    @available(iOS 15.0, *)
    open func apply(_ snapshot: NSDiffableDataSourceSnapshot<SectionIdentifierType, ItemIdentifierType>, animatingDifferences: Bool = true) async {
        apply(snapshot, animatingDifferences: animatingDifferences, completion: nil)
    }

    @available(iOS 15.0, *)
    open func applySnapshotUsingReloadData(_ snapshot: NSDiffableDataSourceSnapshot<SectionIdentifierType, ItemIdentifierType>, completion: (() -> Void)? = nil) {
        apply(snapshot, animatingDifferences: false, completion: completion)
    }

    open func snapshot() -> NSDiffableDataSourceSnapshot<SectionIdentifierType, ItemIdentifierType> {
        current
    }

    open func itemIdentifier(for indexPath: IndexPath) -> ItemIdentifierType? {
        let sections = current.sectionIdentifiers
        guard indexPath.section >= 0, indexPath.section < sections.count else { return nil }
        let items = current.itemIdentifiers(inSection: sections[indexPath.section])
        guard indexPath.row >= 0, indexPath.row < items.count else { return nil }
        return items[indexPath.row]
    }

    open func indexPath(for itemIdentifier: ItemIdentifierType) -> IndexPath? {
        for (s, section) in current.sectionIdentifiers.enumerated() {
            if let i = current.itemIdentifiers(inSection: section).firstIndex(of: itemIdentifier) {
                return IndexPath(row: i, section: s)
            }
        }
        return nil
    }

    @available(iOS 15.0, *)
    open func sectionIdentifier(for index: Int) -> SectionIdentifierType? {
        let sections = current.sectionIdentifiers
        return index >= 0 && index < sections.count ? sections[index] : nil
    }

    @available(iOS 15.0, *)
    open func index(for sectionIdentifier: SectionIdentifierType) -> Int? {
        current.indexOfSection(sectionIdentifier)
    }

    @objc open func numberOfSections(in tableView: UITableView) -> Int {
        current.numberOfSections
    }

    @objc open func tableView(_ tableView: UITableView, numberOfRowsInSection section: Int) -> Int {
        let sections = current.sectionIdentifiers
        guard section >= 0, section < sections.count else { return 0 }
        return current.numberOfItems(inSection: sections[section])
    }

    @objc open func tableView(_ tableView: UITableView, cellForRowAt indexPath: IndexPath) -> UITableViewCell {
        guard let item = itemIdentifier(for: indexPath), let cell = cellProvider(tableView, indexPath, item) else {
            fatalError("UITableViewDiffableDataSource: the cell provider returned no cell for \(indexPath)")
        }
        return cell
    }

    @objc open func tableView(_ tableView: UITableView, titleForHeaderInSection section: Int) -> String? { nil }
    @objc open func tableView(_ tableView: UITableView, titleForFooterInSection section: Int) -> String? { nil }
    @objc open func tableView(_ tableView: UITableView, canEditRowAt indexPath: IndexPath) -> Bool { false }
    @objc open func tableView(_ tableView: UITableView, canMoveRowAt indexPath: IndexPath) -> Bool { false }
    @objc open func tableView(_ tableView: UITableView, commit editingStyle: UITableViewCell.EditingStyle, forRowAt indexPath: IndexPath) {}
    @objc open func tableView(_ tableView: UITableView, moveRowAt sourceIndexPath: IndexPath, to destinationIndexPath: IndexPath) {}
}
